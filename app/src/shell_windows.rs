// The crate denies `unsafe_code`; COM interop is the single reviewed exception (ADR-0002).
#![allow(unsafe_code)]

//! Windows shell integration: an explicit AppUserModelID plus a taskbar Jump List with recent
//! documents and common tasks.
//!
//! All failures are non-fatal. If COM is unavailable (locked-down session, unsupported shell, or a
//! Wine environment), FireCraft still starts normally and logs the reason to stderr.

use std::path::PathBuf;

use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Shell::Common::{IObjectArray, IObjectCollection};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{
    ICustomDestinationList, IShellLinkW, SetCurrentProcessExplicitAppUserModelID,
};
use windows::core::{GUID, HSTRING, Interface};

pub const APP_USER_MODEL_ID: &str = "FireCraft.Editor";

const CLSID_DESTINATION_LIST: GUID = GUID::from_u128(0x77f10cf0_3db5_4966_b520_b7c54fd35ed6);
const CLSID_ENUMERABLE_OBJECT_COLLECTION: GUID =
    GUID::from_u128(0x2d3468c1_36a7_43b6_ac24_d3f02fd9607a);
const CLSID_SHELL_LINK: GUID = GUID::from_u128(0x00021401_0000_0000_c000_000000000046);

/// Must be called before the first window is created so Windows groups the taskbar button under
/// FireCraft instead of the host process.
pub fn init_app_id() {
    if let Err(err) = unsafe {
        SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(APP_USER_MODEL_ID))
            .map_err(|e| e.to_string())
    } {
        eprintln!("FireCraft: could not set AppUserModelID: {err}");
    }
}

/// Replaces the current Jump List. Called at startup (to install tasks) and whenever the recent
/// document list changes.
pub fn update_jump_list(recent_files: &[PathBuf]) {
    if let Err(err) = unsafe { rebuild(recent_files) } {
        // A missing shell, disabled taskbar, or Wine is not a startup blocker.
        eprintln!("FireCraft: Jump List unavailable: {err}");
    }
}

unsafe fn rebuild(recent_files: &[PathBuf]) -> Result<(), String> {
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let exe_w = HSTRING::from(exe.to_string_lossy().as_ref());

    let destinations: ICustomDestinationList =
        unsafe { CoCreateInstance(&CLSID_DESTINATION_LIST, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| format!("CoCreateInstance(DestinationList): {e}"))?;
    unsafe { destinations.SetAppID(&HSTRING::from(APP_USER_MODEL_ID)) }
        .map_err(|e| format!("SetAppID: {e}"))?;

    let mut min_slots = 0u32;
    let _removed: IObjectArray =
        unsafe { destinations.BeginList(&mut min_slots) }.map_err(|e| format!("BeginList: {e}"))?;

    let existing_recent: Vec<&PathBuf> = recent_files
        .iter()
        .filter(|p| p.is_file())
        .take(10)
        .collect();
    if !existing_recent.is_empty() {
        let recent = unsafe { new_collection() }?;
        for path in existing_recent {
            let display = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.display().to_string());
            let link = unsafe { new_link(&exe_w, &format!("\"{}\"", path.display()), &display)? };
            unsafe { recent.AddObject(&link) }.map_err(|e| format!("recent.AddObject: {e}"))?;
        }
        let recent_array: IObjectArray = recent.cast().map_err(|e| format!("recent.cast: {e}"))?;
        unsafe { destinations.AppendCategory(&HSTRING::from("Recent Documents"), &recent_array) }
            .map_err(|e| format!("AppendCategory: {e}"))?;
    }

    let tasks = unsafe { new_collection() }?;
    for (label, args) in [("New Document", "--new"), ("About FireCraft", "--about")] {
        let link = unsafe { new_link(&exe_w, args, label)? };
        unsafe { tasks.AddObject(&link) }.map_err(|e| format!("tasks.AddObject({label}): {e}"))?;
    }
    let task_array: IObjectArray = tasks.cast().map_err(|e| format!("tasks.cast: {e}"))?;
    unsafe { destinations.AddUserTasks(&task_array) }.map_err(|e| format!("AddUserTasks: {e}"))?;
    unsafe { destinations.CommitList() }.map_err(|e| format!("CommitList: {e}"))?;
    Ok(())
}

unsafe fn new_collection() -> Result<IObjectCollection, String> {
    unsafe {
        CoCreateInstance(
            &CLSID_ENUMERABLE_OBJECT_COLLECTION,
            None,
            CLSCTX_INPROC_SERVER,
        )
    }
    .map_err(|e| e.to_string())
}

const PKEY_TITLE: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0xf29f85e0_4ff9_1068_ab91_08002b27b3d9),
    pid: 2,
};

unsafe fn new_link(
    executable: &HSTRING,
    arguments: &str,
    description: &str,
) -> Result<IShellLinkW, String> {
    let link: IShellLinkW =
        unsafe { CoCreateInstance(&CLSID_SHELL_LINK, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| e.to_string())?;
    unsafe { link.SetPath(executable) }.map_err(|e| e.to_string())?;
    unsafe { link.SetArguments(&HSTRING::from(arguments)) }.map_err(|e| e.to_string())?;
    unsafe { link.SetDescription(&HSTRING::from(description)) }.map_err(|e| e.to_string())?;
    unsafe { link.SetIconLocation(executable, 0) }.map_err(|e| e.to_string())?;
    if let Ok(props) = link.cast::<IPropertyStore>() {
        let title = PROPVARIANT::from(description);
        let _ = unsafe { props.SetValue(&PKEY_TITLE, &title) };
        let _ = unsafe { props.Commit() };
    }
    Ok(link)
}

/// Shows the native Windows Open dialog. `Ok(None)` means the user cancelled.
///
/// The in-app file browser stays the cross-platform fallback (and is required on the
/// web), but on Windows File > Open should use the shell dialog: it has the places
/// bar, remembers the last folder, and handles UNC/network paths that the built-in
/// browser mishandles (issue #249).
#[cfg_attr(test, allow(dead_code))]
pub fn open_file_dialog(title: &str) -> Result<Option<PathBuf>, String> {
    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let dialog: windows::Win32::UI::Shell::IFileOpenDialog = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        CoCreateInstance(
            &windows::Win32::UI::Shell::FileOpenDialog,
            None,
            CLSCTX_INPROC_SERVER,
        )
        .map_err(|e| format!("Could not create the Windows Open dialog: {e}"))?
    };
    unsafe {
        let mut options = dialog
            .GetOptions()
            .map_err(|e| format!("Could not configure the Windows Open dialog: {e}"))?;
        options |= windows::Win32::UI::Shell::FOS_FORCEFILESYSTEM
            | windows::Win32::UI::Shell::FOS_FILEMUSTEXIST
            | windows::Win32::UI::Shell::FOS_PATHMUSTEXIST;
        dialog
            .SetOptions(options)
            .map_err(|e| format!("Could not configure the Windows Open dialog: {e}"))?;
        let title_wide = wide(title);
        dialog
            .SetTitle(windows::core::PCWSTR(title_wide.as_ptr()))
            .map_err(|e| format!("Could not configure the Windows Open dialog: {e}"))?;

        let supported_name = wide("All supported files");
        let supported_spec =
            wide("*.fw.png;*.png;*.jpg;*.jpeg;*.gif;*.webp;*.tiff;*.bmp;*.ico;*.svg;*.json");
        let all_name = wide("All files");
        let all_spec = wide("*.*");
        let filters = [
            windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC {
                pszName: windows::core::PCWSTR(supported_name.as_ptr()),
                pszSpec: windows::core::PCWSTR(supported_spec.as_ptr()),
            },
            windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC {
                pszName: windows::core::PCWSTR(all_name.as_ptr()),
                pszSpec: windows::core::PCWSTR(all_spec.as_ptr()),
            },
        ];
        dialog
            .SetFileTypes(&filters)
            .map_err(|e| format!("Could not configure the Windows Open dialog: {e}"))?;

        match dialog.Show(None) {
            Ok(()) => {}
            // HRESULT_FROM_WIN32(ERROR_CANCELLED): the user closed the dialog.
            Err(e) if e.code().0 == 0x8007_04C7u32 as i32 => return Ok(None),
            Err(e) => return Err(format!("The Windows Open dialog failed: {e}")),
        }

        let item = dialog
            .GetResult()
            .map_err(|e| format!("Could not read the chosen file: {e}"))?;
        let name = item
            .GetDisplayName(windows::Win32::UI::Shell::SIGDN_FILESYSPATH)
            .map_err(|e| format!("Could not read the chosen file path: {e}"))?;
        let path = name
            .to_string()
            .map_err(|e| format!("Could not decode the chosen file path: {e}"))?;
        Ok(Some(PathBuf::from(path)))
    }
}

/// Shows the native Windows Save As dialog. `Ok(None)` means the user cancelled.
#[cfg_attr(test, allow(dead_code))]
pub fn save_file_dialog(title: &str, default_name: &str) -> Result<Option<PathBuf>, String> {
    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let dialog: windows::Win32::UI::Shell::IFileSaveDialog = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        CoCreateInstance(
            &windows::Win32::UI::Shell::FileSaveDialog,
            None,
            CLSCTX_INPROC_SERVER,
        )
        .map_err(|e| format!("Could not create the Windows Save dialog: {e}"))?
    };
    unsafe {
        let mut options = dialog
            .GetOptions()
            .map_err(|e| format!("Could not configure the Windows Save dialog: {e}"))?;
        options |= windows::Win32::UI::Shell::FOS_FORCEFILESYSTEM
            | windows::Win32::UI::Shell::FOS_OVERWRITEPROMPT
            | windows::Win32::UI::Shell::FOS_PATHMUSTEXIST;
        dialog
            .SetOptions(options)
            .map_err(|e| format!("Could not configure the Windows Save dialog: {e}"))?;
        let title_wide = wide(title);
        dialog
            .SetTitle(windows::core::PCWSTR(title_wide.as_ptr()))
            .map_err(|e| format!("Could not configure the Windows Save dialog: {e}"))?;
        if !default_name.is_empty() {
            let name_wide = wide(default_name);
            let _ = dialog.SetFileName(windows::core::PCWSTR(name_wide.as_ptr()));
        }
        let ext_wide = wide("fw.png");
        let _ = dialog.SetDefaultExtension(windows::core::PCWSTR(ext_wide.as_ptr()));

        let fw_name = wide("Fireworks Layered PNG (*.fw.png)");
        let fw_spec = wide("*.fw.png");
        let png_name = wide("PNG Image (*.png)");
        let png_spec = wide("*.png");
        let svg_name = wide("SVG Vector (*.svg)");
        let svg_spec = wide("*.svg");
        let all_name = wide("All files (*.*)");
        let all_spec = wide("*.*");
        let filters = [
            windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC {
                pszName: windows::core::PCWSTR(fw_name.as_ptr()),
                pszSpec: windows::core::PCWSTR(fw_spec.as_ptr()),
            },
            windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC {
                pszName: windows::core::PCWSTR(png_name.as_ptr()),
                pszSpec: windows::core::PCWSTR(png_spec.as_ptr()),
            },
            windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC {
                pszName: windows::core::PCWSTR(svg_name.as_ptr()),
                pszSpec: windows::core::PCWSTR(svg_spec.as_ptr()),
            },
            windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC {
                pszName: windows::core::PCWSTR(all_name.as_ptr()),
                pszSpec: windows::core::PCWSTR(all_spec.as_ptr()),
            },
        ];
        dialog
            .SetFileTypes(&filters)
            .map_err(|e| format!("Could not configure the Windows Save dialog: {e}"))?;

        match dialog.Show(None) {
            Ok(()) => {}
            Err(e) if e.code().0 == 0x8007_04C7u32 as i32 => return Ok(None),
            Err(e) => return Err(format!("The Windows Save dialog failed: {e}")),
        }

        let item = dialog
            .GetResult()
            .map_err(|e| format!("Could not read the chosen save path: {e}"))?;
        let name = item
            .GetDisplayName(windows::Win32::UI::Shell::SIGDN_FILESYSPATH)
            .map_err(|e| format!("Could not read the chosen save path: {e}"))?;
        let path = name
            .to_string()
            .map_err(|e| format!("Could not decode the chosen save path: {e}"))?;
        Ok(Some(PathBuf::from(path)))
    }
}

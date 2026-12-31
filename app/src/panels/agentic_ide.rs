//! Browser-hosted Monaco IDE extension bridge.

pub const EXTENSION_ID: &str = "core.agentic-ide";

pub fn open(app: &mut crate::app::FireCraft) {
    if !app.code_workspace.extension_enabled(EXTENSION_ID) {
        app.status = "Enable Agentic IDE in Extensions before opening it".to_string();
        return;
    }
    app.code_workspace.agentic_ide_open = true;
    #[cfg(target_arch = "wasm32")]
    {
        let result = web_sys::window()
            .and_then(|window| {
                let event = web_sys::Event::new("firecraft-agentic-ide-open").ok()?;
                window.dispatch_event(&event).ok()?;
                Some(())
            })
            .ok_or_else(|| "Agentic IDE could not open in this browser.".to_string());
        app.status = match result {
            Ok(()) => "Opened bundled Agentic IDE".to_string(),
            Err(error) => error,
        };
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        app.status = "Agentic IDE is available in the FireCraft browser build.".to_string();
    }
}

pub fn reconcile(app: &mut crate::app::FireCraft) {
    if app.code_workspace.agentic_ide_open && !app.code_workspace.extension_enabled(EXTENSION_ID) {
        app.code_workspace.agentic_ide_open = false;
        #[cfg(target_arch = "wasm32")]
        if let Some(window) = web_sys::window()
            && let Ok(event) = web_sys::Event::new("firecraft-agentic-ide-close-request")
        {
            let _ = window.dispatch_event(&event);
        }
    }
}

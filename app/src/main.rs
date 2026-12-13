//! GUI entry point. The Windows subsystem attribute keeps the editor
//! console-free in every profile (debug included); headless CLI and MCP stdio
//! use the separate console binary `firecraft-cli`.

#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    firecraft::gui_main();
}

//! Console entry point for the headless CLI and the MCP stdio server.
//!
//! Kept as a separate binary so the GUI can carry the Windows GUI subsystem
//! attribute (no terminal window) while this one keeps a console for stdio.

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1
        && !args[1].starts_with("--screenshot")
        && args[1] != "--demo"
        && args[1] != "--tab"
        && args[1] != "--splash"
        && let Some(code) = firecraft::cli_main(&args)
    {
        std::process::exit(code);
    }
    eprintln!(
        "No valid headless command given. Run `firecraft-cli --help` for the available verbs, \
         or start the GUI with `firecraft`."
    );
    std::process::exit(2);
}

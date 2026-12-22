// Evita abrir una ventana de consola extra en Windows en modo release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Modo puente ultra-rápido (sub-sistema GUI = 0 ventanas de consola) para Claude Code statusLine
    if std::env::args().any(|a| a == "--claude-statusline") {
        growthdock_lib::run_claude_statusline_bridge();
        return;
    }
    if let Some(flag) = std::env::args().nth(1).filter(|arg| {
        matches!(
            arg.as_str(),
            "--gemini-after-model" | "--antigravity-statusline"
        )
    }) {
        growthdock_lib::run_google_meter(&flag);
        return;
    }
    growthdock_lib::run();
}

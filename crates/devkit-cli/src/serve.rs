//! `devkit serve` and `devkit tui`.

use crate::common::config;
use devkit_core::{BacklogConfig, SystemDecl, Workspace};

/// WEB-001: serves until stopped, on the first free port from the
/// configured one, and always prints the address.
pub(crate) fn serve(
    ws: &Workspace,
    scope: Option<&SystemDecl>,
    port: Option<u16>,
    no_open: bool,
) -> Result<(), String> {
    let (server, cfg) = bind_web(ws, scope, port)?;
    let url = server.url();
    println!("devkit board: {url}  (Ctrl+C stops it)");
    if cfg.auto_open_browser && !no_open {
        let _ = open_browser(&url);
    }
    server.run();
    Ok(())
}

fn bind_web(
    ws: &Workspace,
    scope: Option<&SystemDecl>,
    port: Option<u16>,
) -> Result<(devkit_web::Server, BacklogConfig), String> {
    let sys = scope.unwrap_or(&ws.config.systems[0]);
    let cfg = config(ws, sys)?;
    let server = devkit_web::bind(
        &ws.root,
        port.unwrap_or(cfg.default_port),
        Some(sys.name.clone()),
    )?;
    Ok((server, cfg))
}

/// TUI-001, TUI-011: the terminal board; with `web` (port, open) it also
/// serves the web board on a thread that ends with the process.
pub(crate) fn tui(
    ws: &Workspace,
    scope: Option<&SystemDecl>,
    web: Option<(Option<u16>, bool)>,
) -> Result<(), String> {
    devkit_tui::need_terminal()?;
    let mut url = None;
    if let Some((port, open)) = web {
        let (server, _) = bind_web(ws, scope, port)?;
        let u = server.url();
        std::thread::spawn(move || server.run());
        if open {
            let _ = open_browser(&u);
        }
        url = Some(u);
    }
    devkit_tui::run(&ws.root, scope.map(|s| s.name.as_str()), url.as_deref())
}

fn open_browser(url: &str) -> std::io::Result<std::process::Child> {
    use std::process::Command;
    if cfg!(windows) {
        Command::new("cmd").args(["/C", "start", "", url]).spawn()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(url).spawn()
    } else {
        Command::new("xdg-open").arg(url).spawn()
    }
}

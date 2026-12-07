// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-window-manager — SigmaOS window manager state CLI
#![forbid(unsafe_code)]

use sigmaos_window_manager::workspace::{Window, WindowLayout, WindowManager, Workspace};
use sigmaos_window_manager::{Component, Config, WindowManagerComponent};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/window-manager.json")
}

fn load() -> WindowManager {
    let path = state_path();
    if path.exists() {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(wm) = serde_json::from_str::<WindowManager>(&text) {
                return wm;
            }
        }
    }
    WindowManager::new()
}

fn save(wm: &WindowManager) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(wm).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn parse_layout(s: &str) -> Result<WindowLayout, String> {
    match s.to_lowercase().as_str() {
        "tiling" => Ok(WindowLayout::Tiling),
        "floating" => Ok(WindowLayout::Floating),
        "fullscreen" => Ok(WindowLayout::Fullscreen),
        other => Err(format!("unknown layout '{other}'")),
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-window-manager <command> [args]");
    eprintln!("commands:");
    eprintln!("  run                          start the window manager service");
    eprintln!("  status                       service status");
    eprintln!("  health                       health check");
    eprintln!("  workspaces                   list workspaces");
    eprintln!("  ws add <id> <name> [layout]");
    eprintln!("  ws remove <id>");
    eprintln!("  ws switch <id>");
    eprintln!("  win add <ws-id> <win-id> <title>");
    eprintln!("  win remove <ws-id> <win-id>");
    eprintln!("  layout <ws-id> <tiling|floating|fullscreen>");
    eprintln!("  config                       show effective config");
    eprintln!("  path                         state file path");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "run" => {
                let mut c = WindowManagerComponent::new(Config::default());
                c.initialize().map_err(|e| e.to_string())?;
                println!("SigmaOS window-manager running");
                let _ = c.shutdown();
            }
            "status" => {
                let mut c = WindowManagerComponent::new(Config::default());
                c.initialize().map_err(|e| e.to_string())?;
                println!("status: running");
                let _ = c.shutdown();
            }
            "health" => {
                let mut c = WindowManagerComponent::new(Config::default());
                c.initialize().map_err(|e| e.to_string())?;
                match c.health_check() {
                    Ok(()) => println!("healthy"),
                    Err(e) => return Err(e.to_string()),
                }
                let _ = c.shutdown();
            }
            "config" => {
                let cfg = Config::default();
                cfg.validate().map_err(|e| e.to_string())?;
                println!("enabled: {}", cfg.enabled);
                println!("log_level: {}", cfg.log_level);
                println!("default_layout: {}", cfg.default_layout);
            }
            "path" => println!("{}", state_path().display()),
            "workspaces" => {
                let wm = load();
                for ws in wm.workspaces() {
                    let marker = if Some(ws.id) == wm.active_workspace().map(|w| w.id) {
                        "*"
                    } else {
                        " "
                    };
                    println!(
                        "{} {} [{}] windows={}",
                        marker,
                        ws.id,
                        ws.name,
                        ws.window_count()
                    );
                }
            }
            "ws" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-window-manager ws <add|remove|switch> ...".into());
                }
                let mut wm = load();
                match args[1].as_str() {
                    "add" => {
                        if args.len() < 4 {
                            return Err(
                                "usage: sigmaos-window-manager ws add <id> <name> [layout]".into(),
                            );
                        }
                        let id: u32 = args[2].parse().map_err(|_| "invalid id".to_string())?;
                        let layout = match args.get(4) {
                            Some(l) => parse_layout(l)?,
                            None => WindowLayout::Tiling,
                        };
                        let mut ws = Workspace::new(id, &args[3]);
                        ws.set_layout(layout);
                        wm.add_workspace(ws);
                        save(&wm)?;
                        println!("workspace {} added", args[2]);
                    }
                    "remove" => {
                        if args.len() != 3 {
                            return Err("usage: sigmaos-window-manager ws remove <id>".into());
                        }
                        let id: u32 = args[2].parse().map_err(|_| "invalid id".to_string())?;
                        wm.remove_workspace(id).map_err(|e| e)?;
                        save(&wm)?;
                        println!("workspace {} removed", args[2]);
                    }
                    "switch" => {
                        if args.len() != 3 {
                            return Err("usage: sigmaos-window-manager ws switch <id>".into());
                        }
                        let id: u32 = args[2].parse().map_err(|_| "invalid id".to_string())?;
                        wm.switch_to(id).map_err(|e| e)?;
                        save(&wm)?;
                        println!("switched to workspace {}", args[2]);
                    }
                    other => return Err(format!("unknown ws command: {other}")),
                }
            }
            "win" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-window-manager win <add|remove> ...".into());
                }
                let mut wm = load();
                match args[1].as_str() {
                    "add" => {
                        if args.len() != 5 {
                            return Err(
                                "usage: sigmaos-window-manager win add <ws-id> <win-id> <title>"
                                    .into(),
                            );
                        }
                        let wsid: u32 = args[2].parse().map_err(|_| "invalid ws id".to_string())?;
                        let winid: u32 =
                            args[3].parse().map_err(|_| "invalid win id".to_string())?;
                        let ws = wm
                            .workspace_mut(wsid)
                            .ok_or_else(|| format!("workspace {wsid} not found"))?;
                        ws.add_window(Window::new(winid, &args[4]));
                        save(&wm)?;
                        println!("window {} added to workspace {}", args[3], args[2]);
                    }
                    "remove" => {
                        if args.len() != 4 {
                            return Err(
                                "usage: sigmaos-window-manager win remove <ws-id> <win-id>".into(),
                            );
                        }
                        let wsid: u32 = args[2].parse().map_err(|_| "invalid ws id".to_string())?;
                        let winid: u32 =
                            args[3].parse().map_err(|_| "invalid win id".to_string())?;
                        let ws = wm
                            .workspace_mut(wsid)
                            .ok_or_else(|| format!("workspace {wsid} not found"))?;
                        ws.remove_window(winid);
                        save(&wm)?;
                        println!("window {} removed from workspace {}", args[3], args[2]);
                    }
                    other => return Err(format!("unknown win command: {other}")),
                }
            }
            "layout" => {
                if args.len() != 3 {
                    return Err(
                        "usage: sigmaos-window-manager layout <ws-id> <tiling|floating|fullscreen>"
                            .into(),
                    );
                }
                let wsid: u32 = args[1].parse().map_err(|_| "invalid ws id".to_string())?;
                let layout = parse_layout(&args[2])?;
                let mut wm = load();
                let ws = wm
                    .workspace_mut(wsid)
                    .ok_or_else(|| format!("workspace {wsid} not found"))?;
                ws.set_layout(layout.clone());
                save(&wm)?;
                println!("workspace {} layout -> {:?}", args[1], layout);
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-window-manager: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}

# SigmaOS-window-manager

Tiling and stacking window manager for SigmaOS managing workspaces, focus, layouts, and keybindings

- **Category:** Desktop/UI
- **Engine:** window_manager
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.

## Commands

```sh
usage: sigmaos-window-manager <command> [args]
commands:
  run                          start the window manager service
  status                       service status
  health                       health check
  workspaces                   list workspaces
  ws add <id> <name> [layout]
  ws remove <id>
  ws switch <id>
  win add <ws-id> <win-id> <title>
  win remove <ws-id> <win-id>
  layout <ws-id> <tiling|floating|fullscreen>
  config                       show effective config
  path                         state file path
```

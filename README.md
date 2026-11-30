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

`sigmaos-window-manager` — Window manager controller.

- `list/focus/move/resize/layout`
- State persists under `$XDG_STATE_HOME/sigmaos/` or `$XDG_CONFIG_HOME/sigmaos/`.

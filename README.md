# tauri-plugin-dialog macOS Keyboard Bug Reproduction

Minimal reproduction of a bug where initializing `tauri-plugin-dialog` on macOS causes keyboard input to become inverted.

## The Bug

When `tauri_plugin_dialog::init()` is called, keyboard input stops working normally. Users must **hold Command (⌘)** to type. Without holding ⌘, keys don't register or trigger incorrect actions.

## Steps to Reproduce

```bash
npm install
npm run tauri dev
```

Then try typing in the input field. The keyboard will be broken.

## Workaround

Comment out the plugin initialization in `src-tauri/src/lib.rs`:

```rust
// .plugin(tauri_plugin_dialog::init())  // Comment this line
```

Keyboard works normally without the plugin.

## Environment

- macOS 15.x (Darwin 25.3.0)
- Tauri 2.2+
- tauri-plugin-dialog 2.2+

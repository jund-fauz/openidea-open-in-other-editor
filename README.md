# Open in Other Editor (OpenIDEA plugin)

Opens the current project, and the current file at the caret, in a VS Code-based editor. The OpenIDEA counterpart of the JetBrains plugin `open-in-editor-plugin`.

- Supports Qoder, VS Code, Cursor, Windsurf, Trae, VSCodium, Antigravity, and one custom CLI.
- **Open in Default Editor**: `Ctrl+Alt+Shift+O`, the editor, tab and Project view context menus, and the Tools menu.
- **Open in Editor...**: pick an editor for a single use.
- The default editor is a setting of the plugin. *Automatic* takes the first installed one, in the order above.
- Launch command: `<cli> <projectRoot> --goto <file>:<line>:<column>`.

## Permissions

Each editor has its own `process:` permission; allow the ones you use. The IDE finds the program on `PATH` when you allow it. For an editor that isn't on `PATH`, or for `process:custom-editor`, click **Choose executable…** next to the permission. Projects opened in Restricted Mode can't launch anything.

## Build

```bash
cargo test
../.tools/bin/openidea-plugin build   # dist/plugin.wasm, checked like an install
../.tools/bin/openidea-plugin pack    # jund-fauz.open-in-other-editor-<version>.oiplugin
```

The SDK comes from the OpenIDEA tag in `Cargo.toml`. Keep the version in `plugin.toml` and `Cargo.toml` equal.

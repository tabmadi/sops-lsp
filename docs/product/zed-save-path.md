# How Zed saves a buffer, and what that allows a SOPS editor

- **As of:** 2026-12-04
- **Zed source read:** `main` at [`cbe8228`](https://github.com/zed-industries/zed/tree/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7). Each finding comes from the source. None was tested in a running Zed.
- **SOPS read:** 3.13.3, from the dev shell.

This research binds nothing until an ADR cites it, per [ADR-0701](../adr/0701-product-design-and-discovery.md). [ADR-1000](../adr/1000-write-direction.md) cites it. The other SOPS extensions and the upstream threads are in [sops-extensions-for-zed.md](sops-extensions-for-zed.md).

## The LSP client of Zed

| Capability | Zed declares it | Source |
| --- | --- | --- |
| `workspace/applyEdit` | yes | [`lsp.rs:937`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/lsp/src/lsp.rs#L937) |
| `textDocument/didSave` | yes | [`lsp.rs:1094`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/lsp/src/lsp.rs#L1094) |
| `window/showDocument` | yes | [`lsp.rs:1152`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/lsp/src/lsp.rs#L1152) |
| `textDocument/willSave` | no | The name occurs nowhere in `crates/lsp` or `crates/project` |
| `textDocument/willSaveWaitUntil` | no | The name occurs nowhere in `crates/lsp` or `crates/project` |

`textDocument/willSaveWaitUntil` is the LSP request that lets a server change a buffer before the editor writes it. Without it, a language server learns of a save only after the bytes are on disk.

## The extension API of Zed

The WIT world `since_v0.8.0` in `crates/extension_api/wit` exports these hooks: language server commands and settings, completion and symbol labels, slash commands, context servers, debug adapters, and docs indexing. No hook reads, writes, or transforms the content of a buffer or a file. An extension cannot see a save.

## The save path

`Editor::save` in [`items.rs`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/editor/src/items.rs#L947) runs the formatters first and then writes the buffer. A formatter can be a language server, so a server can replace the buffer before the write. This is the closest thing to `willSaveWaitUntil` in Zed. It fails open:

| Path | What reaches the disk | Source |
| --- | --- | --- |
| The formatter returns an error | The buffer as it is. `perform_format` logs the error and returns `Ok` | [`editor.rs:8621`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/editor/src/editor.rs#L8621) |
| The formatter takes more than 5 seconds | The buffer as it is. `FORMAT_TIMEOUT` ends the wait and the save continues | [`editor.rs:317`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/editor/src/editor.rs#L317) |
| `autosave` is `after_delay` | The buffer as it is. Autosave passes `format: false` | [`pane.rs:2536`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/workspace/src/pane.rs#L2536) |
| The action `workspace: save without format` | The buffer as it is | [`pane.rs`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/workspace/src/pane.rs#L2306) |
| A file or a hunk is staged from the git panel | The buffer as it is, and then git stages it | [`git_store.rs:8172`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/project/src/git_store.rs#L8172), [`git.rs:2178`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/editor/src/git.rs#L2178) |
| An LSP rename moves the file | The buffer as it is | [`lsp_store.rs:3843`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/project/src/lsp_store.rs#L3843) |
| `save as` | The buffer as it is | `Editor::save_as` in `items.rs` |

`RealFs::save` opens the target path with `File::create` and writes into it. It does not write a temporary file and rename it. See [`fs.rs:1145`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/fs/src/fs.rs#L1145).

## The session store

`session.restore_unsaved_buffers` is `true` by default, per [`default.json:2780`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/assets/settings/default.json#L2780). With it, `Editor::serialize` writes the full text of each dirty buffer into the SQLite database of Zed after each edit, per [`items.rs:1463`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/editor/src/items.rs#L1463).

A buffer whose ciphertext a server replaced with plaintext is dirty. So the plaintext goes into that database, on disk, with no save.

The setting is in `SettingsContent` and not in `ProjectSettingsContent`, per [`settings_content.rs:303`](https://github.com/zed-industries/zed/blob/cbe8228fc696f69a39b13e707e0f9dde6f3ac0e7/crates/settings_content/src/settings_content.rs#L303). A repo cannot turn it off in `.zed/settings.json`. Only each user can, and then for every file.

## SOPS

| Need | SOPS 3.13.3 | Plaintext on disk |
| --- | --- | --- |
| Decrypt to stdout | `sops decrypt <file>` | none |
| Encrypt a whole document from stdin | `sops encrypt --filename-override <path>` reads stdin and writes stdout. It makes a new data key, so every value changes | none |
| Change one value and keep the data key | `sops set --value-stdin <file> <index>` | none. The file it changes holds only ciphertext |
| Edit through an editor | `sops edit` with `SOPS_EDITOR`. `SOPS_EDITOR` wins over `EDITOR` | a temporary file in `TMPDIR` |

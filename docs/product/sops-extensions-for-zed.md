# SOPS extensions for Zed, upstream threads, and other editors

- **As of:** 2026-12-04

This research binds nothing until an ADR cites it, per [ADR-0701](../adr/0701-product-design-and-discovery.md). [ADR-1000](../adr/1000-write-direction.md) cites it. The behavior of Zed itself is in [zed-save-path.md](zed-save-path.md).

## Extensions

None is in the registry of Zed, per [`extensions.toml`](https://github.com/zed-industries/extensions/blob/main/extensions.toml).

[meesk/zed-sops](https://github.com/meesk/zed-sops), read at [`3693a25`](https://github.com/meesk/zed-sops/tree/3693a25), is a TypeScript language server on Node:

1. On `didOpen` of a SOPS file, it runs `sops decrypt` and writes `.decrypted~<name>` next to the file, in the worktree, with the default file mode.
2. It opens that file with `workspace/applyEdit`, as a `CreateFile` and a full-text edit.
3. On `didSave` of that file, it writes the ciphertext it read at open back to the original. Then it runs `sops <file>` with `EDITOR` set to a script that copies the new plaintext from a file in `TMPDIR`.
4. On `didClose`, it deletes `.decrypted~<name>`.

Its plaintext reaches the disk in four places: the sidecar, the file in `TMPDIR`, the temporary file of `sops`, and the session store. A crash leaves the sidecar. No ignore rule keeps git from staging it. A change to the original between open and save is lost. A `SOPS_EDITOR` of the user replaces its script.

[Yt4aZaveta/zed-sops](https://github.com/Yt4aZaveta/zed-sops) uses a diagnostic and a code action, and writes a `.decrypted.<name>` sidecar in the same way.

## Upstream threads

| Thread | State | Says |
| --- | --- | --- |
| [zed-industries/extensions#3004](https://github.com/zed-industries/extensions/issues/3004) | open, `needs infrastructure` | A maintainer: the extension infrastructure does not support this type of extension |
| [zed-industries/zed#8325](https://github.com/zed-industries/zed/issues/8325) | open | Editor hooks such as `on_save`, open to extensions. A comment names SOPS |
| [zed-industries/zed#54203](https://github.com/zed-industries/zed/issues/54203) | open | `zed --wait` does not block when Zed runs. It breaks `SOPS_EDITOR="zed --wait"` |

No issue or discussion in `zed-industries/zed` asks for `willSaveWaitUntil`. Zed takes feature requests as discussions in the category `Feature Requests`.

## Models in other editors

| Editor | Mechanism | Effect |
| --- | --- | --- |
| VS Code | [`FileSystemProvider`](https://code.visualstudio.com/api/references/vscode-api#FileSystemProvider) | An extension owns the read and the write of a URI scheme. The buffer holds plaintext and the provider writes ciphertext |
| Vim and Neovim | [`BufReadCmd` and `BufWriteCmd`](https://vimhelp.org/autocmd.txt.html#BufWriteCmd) | A plugin replaces the read and the write of a file. The buffer stays clean after a save |

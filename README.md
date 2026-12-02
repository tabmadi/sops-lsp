# sops-lsp

[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

A language server for [SOPS](https://github.com/getsops/sops)-encrypted files, and a [Zed](https://zed.dev) extension that runs it.

Editing a SOPS file means `sops edit` in a terminal, or a decrypted file that you must remember to delete. This server moves that into the editor. It replaces the ciphertext in the buffer with plaintext over `workspace/applyEdit`. The encryption stays in the `sops` binary, which the server runs and never reimplements.

## Status

Early. Hovering a value in a SOPS-encrypted document shows its plaintext. Nothing is written: the document is not marked, not edited, and not decrypted to disk.

The write direction depends on the editor. The LSP request `textDocument/willSaveWaitUntil` lets a server rewrite a buffer *before* the editor writes it to disk. It is the only way to re-encrypt with no plaintext on the filesystem. Zed declares `did_save` and not `will_save_wait_until`, in [`crates/lsp/src/lsp.rs`](https://github.com/zed-industries/zed/blob/main/crates/lsp/src/lsp.rs). So any save path in Zed has a window where plaintext exists on disk. This project ships no design that hides that window.

The decrypt direction needs nothing from upstream: Zed already declares `apply_edit` and handles server-to-client `workspace/applyEdit`.

## Install

### As a Zed dev extension

```sh
git clone https://github.com/tabmadi/sops-lsp
cd sops-lsp
cargo build --release          # the server
```

Put the binary `target/release/sops-lsp` on `PATH`. Then in Zed run `zed: install dev extension` and select `editors/zed`.

The extension prefers a `sops-lsp` on `PATH` over anything it has downloaded, so a working build always wins. With no binary on `PATH` it fetches the matching release asset instead.

`sops` itself must be on `PATH`, with your keys configured as usual. The extension passes the shell environment of the worktree to the server, so `SOPS_AGE_KEY_FILE` and the other settings reach it.

## Settings

The server needs the `sops` binary. It is often missing from the PATH a GUI editor inherits, and a
version-managed install is reachable only through a shim or an absolute path. The extension
defaults to what the worktree can resolve. Override it in the `settings.json` of Zed:

```json
{
  "lsp": {
    "sops-lsp": {
      "initialization_options": {
        "sops": { "path": "~/.local/share/mise/shims/sops" }
      }
    }
  }
}
```

`sops` runs in the directory of the edited file. So a shim resolves the version that its project
pins. `.sops.yaml` is found from the file, not from where the editor started. A directory with no pinned version needs an absolute path to the
binary instead.

`lsp.sops-lsp.binary.path` overrides the language server itself, the way it does for any Zed
language server.

## Development

```sh
mise run setup      # git hooks
mise run check      # format, lint, test
mise run build      # the server binary
mise run lint       # clippy over both crates, including the wasm target
```

Rust is pinned by [`rust-toolchain.toml`](rust-toolchain.toml) rather than by mise, because rustup is what Zed invokes when it builds the extension.

## Layout

| Path | What it is |
| --- | --- |
| `src/` | the language server, a native binary |
| `editors/zed/` | the Zed extension: a wasm32-wasip2 cdylib that locates and starts the server |

`editors/zed` is excluded from the workspace and carries its own lockfile, because Zed builds it on its own terms.

## Licence

Apache-2.0.

# ADR-0000: Foundations

- **Status:** Accepted
- **Decides:** A language server for SOPS files runs the `sops` binary, a Zed extension starts it, and plaintext never touches the disk.

## Context

Editing a SOPS file means `sops edit` in a terminal, or a decrypted copy on disk that someone must remember to delete. A language server can show and edit the plaintext in the editor instead.

SOPS already owns key discovery, MAC checks, and the file format. A second implementation of any of them is a security defect.

## Decision drivers

1. **No second implementation of SOPS.**
2. **No plaintext on disk.**
3. **Any editor with LSP can use the server.**

## Considered options

| Option | Driver 1 | Driver 2 | Driver 3 | Verdict |
| --- | --- | --- | --- | --- |
| **A language server that runs the `sops` binary, and a thin Zed extension** | met | met. The plaintext stays in a hover response, per [ADR-1000](1000-write-direction.md) | met | **Chosen** |
| A Zed extension that decrypts in WebAssembly | unmet. It reimplements SOPS | met | unmet | Rejected |

## Decision

| Path | Holds |
| --- | --- |
| `src/` | the server, the native binary `sops-lsp` |
| `editors/zed/` | the Zed extension, a `wasm32-wasip2` library with its own lockfile, outside the workspace |
| `.github/workflows/release.yml` | the four release assets on a `v*` tag. The extension finds them by name |

The server edits no buffer and writes nothing. [ADR-1000](1000-write-direction.md) compares each way to edit without plaintext on disk, the sidecar file included, and what Zed must give first.

**The recipe names are a contract.** The recipes `setup`, `format`, `lint`, `test`, `check`, and `ci` always exist, per [ADR-0103](0103-tasks.md).

**An ADR has a fixed shape.** It has a `Status` and a one-sentence `Decides` line. Its sections are `Context`, `Decision drivers`, `Considered options`, `Decision`, `Consequences`, and `Rules`. `_template.md` holds the shape.

## Consequences

- The server is as safe as the `sops` binary it runs.
- **Saving an edit is not supported.** README.md says so.
- **A renamed release asset breaks every install of the extension.**
- **A server fix reaches a Zed user only with a new version of the extension.** The extension downloads the server release whose tag is its own version. So an extension never runs a server that it was not released with.

## Rules

- The server runs the `sops` binary, and never reimplements SOPS.
- No plaintext reaches the disk.
- The server never logs a decrypted value, at any level and in no error.
- A release asset is named `sops-lsp-<target>.tar.gz`.
- The extension downloads the server release whose tag is `v` and its own version.
- Every ADR has a `Status`, a one-sentence `Decides` line, and the sections of `_template.md`.
- The recipes `setup`, `format`, `lint`, `test`, `check`, and `ci` exist, and their names do not change.

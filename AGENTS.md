# Agent guide

This guide is for any coding agent that works in this repo. `AGENTS.md` is the one standard, and the repo has no per-tool files such as `CLAUDE.md`.

## The one rule that outranks this file

**Humans are the first developers. [README.md](README.md) outranks this file.** It holds what this project is, its status, and the upstream constraint that shapes the design. This file holds only operational hints: how to navigate, build, and run the repo.

## What this repo is

A language server for SOPS-encrypted files, plus the Zed extension that starts it. Two crates:

| Path | Target | Built by |
| --- | --- | --- |
| `src/` | native binary `sops-lsp` | `cargo build`, and the release workflow for each platform |
| `editors/zed/` | `wasm32-wasip2` cdylib | Zed itself, on `zed: install dev extension` |

`editors/zed` is excluded from the workspace and has its own lockfile. Every task that spans both crates names both. A bare `cargo` command at the root does not reach the extension.

## The rules that hold this design together

- **Never reimplement SOPS.** The server shells out to the `sops` binary. Key discovery, MAC checks, and the file format belong to it. A second implementation of any of them is a security defect.
- **Plaintext does not touch the disk.** The plaintext lives only in a hover response, and the server edits no buffer. A plaintext sidecar, a formatter that encrypts on save, and a re-encrypt after the save are each rejected, per [ADR-1000](docs/adr/1000-write-direction.md). Edit support waits on Zed, and [issue #2](https://github.com/tabmadi/sops-lsp/issues/2) tracks it.
- **The server never logs a decrypted value**, including at debug level, and including in an error it returns to the client.
- **Rust is pinned by `flake.lock`**, through rust-overlay in `flake.nix`. One Linux job cross-builds every release asset in the dev shell, per [ADR-0110](docs/adr/0110-rust.md).

## Working in the repo

- The toolchain is Nix with flakes. Allow direnv, or run `nix develop`, and run each task as `just <recipe>`. `just setup` installs the git hooks.
- `just check` runs every linter and the tests. `just lint-rust` covers both crates, including a clippy pass against the wasm target. `just ci` runs every check of `flake.nix` in the Nix sandbox.
- Lint policy lives in the `[lints]` tables of `Cargo.toml`, not in the recipe or in CI flags. A lint exception goes there with the reason, so `cargo clippy` alone reproduces CI.
- CI is [.github/workflows/check.yml](.github/workflows/check.yml), which runs `just ci`. [.github/workflows/release.yml](.github/workflows/release.yml) builds the four release assets on a `v*` tag, and the extension resolves them by name. Renaming an asset breaks installation for everyone.
- `examples/` holds an encrypted file in each text format of SOPS and the test key that opens them. `tests/examples.rs` runs the server over them. A change to how the server reads a format adds or changes a file there.
- The decisions are in [docs/adr/](docs/adr/README.md).

## Commits

- **Conventional Commits, enforced.** The `commit-msg` hook runs `cog verify`, so a malformed message is rejected locally.
- A commit message is a title only, with no body and no footer.
- Never push unless asked to.

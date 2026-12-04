# sops-lsp

[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

A language server for [SOPS](https://github.com/getsops/sops)-encrypted files, and a [Zed](https://zed.dev) extension that runs it.

## What it does

Editing a SOPS file means `sops edit` in a terminal, or a decrypted file that you must remember to delete. This server shows the plaintext in the editor with no file on disk. The encryption stays in the `sops` binary, which the server runs and never reimplements.

It reads every text format of SOPS: YAML, JSON, dotenv, and INI. Zed has the `Env` language built in, and INI needs the `ini` extension of Zed. A file in the binary format of SOPS has no text to hover.

Hovering a value in a SOPS-encrypted document shows its plaintext. Nothing is written: the document is not marked, not edited, and not decrypted to disk.

Editing in place depends on Zed. Zed sends no `textDocument/willSaveWaitUntil`, so a server cannot encrypt a buffer before Zed writes it. Zed also stores the text of each unsaved buffer in its own database, so decrypted text in a buffer reaches the disk with no save. Every SOPS extension for Zed that edits in place puts plaintext on disk. This project does not. [ADR-1000](docs/adr/1000-write-direction.md) compares each option, and [issue #2](https://github.com/tabmadi/sops-lsp/issues/2) tracks edit support.

## Getting started

### Install as a Zed dev extension

1. Build the server, and put `result/bin/sops-lsp` on `PATH`:

   ```sh
   git clone https://github.com/tabmadi/sops-lsp
   cd sops-lsp
   nix build
   ```

2. Start Zed from the dev shell, with `nix develop --command zed .`. Arch Linux and nixpkgs name the command `zeditor`. Zed builds a dev extension with the `cargo` on its own `PATH`, and the dev shell has Rust with the `wasm32-wasip2` target.
3. In Zed, run `zed: install dev extension` and select `editors/zed`.
4. For INI files, install the `ini` extension. Zed suggests it when you open an `.ini` file.

The extension prefers a `sops-lsp` on `PATH` over anything it has downloaded, so a local build always wins. With no binary on `PATH`, it downloads the matching release asset.

`sops` must be on `PATH`, with your keys configured as usual. The extension passes the shell environment of the worktree to the server, so `SOPS_AGE_KEY_FILE` and the other settings reach it.

### Develop

Allow direnv, or run `nix develop`. Then run each task through `just`:

```sh
just setup    # build the dev shell and install the git hooks
just check    # every linter and the tests
just build    # the server binary
just ci       # every check of flake.nix, in the Nix sandbox
```

`just` lists every recipe. [AGENTS.md](AGENTS.md) describes the layout of the repo.

[examples/](examples/README.md) holds an encrypted file in each format of SOPS, with a test key. The dev shell has `sops`, the test key, and a `sops-lsp` that runs the current source. So the files in `examples/` decrypt in Zed with no more setup. `just test` hovers the same files.

## Configuration

The server needs the `sops` binary. It is often missing from the `PATH` that a GUI editor inherits. The extension uses the `sops` that the worktree resolves. To use another one, set its path in the `settings.json` of Zed:

```json
{
  "lsp": {
    "sops-lsp": {
      "initialization_options": {
        "sops": { "path": "/home/me/.nix-profile/bin/sops" }
      }
    }
  }
}
```

`sops` runs in the folder of the edited file, so it finds `.sops.yaml` from the file and not from where Zed started.

`lsp.sops-lsp.binary.path` overrides the language server itself, as for any Zed language server.

### The environment of the server

The server and `sops` get the environment of the project from Zed, and `sops` finds its keys there, such as `SOPS_AGE_KEY_FILE`. Zed takes that environment in one of two ways:

- When you open a project from a terminal with `zed`, Zed uses the environment of that terminal. It does not load the `.envrc` of the project. So run `zed` from a terminal in which direnv has loaded the project.
- When you open a project from the launcher of your desktop, Zed loads the `.envrc` of the project with direnv.

If a hover shows that `sops` cannot run or cannot find a key, check that the environment of the project has them.

## Decisions

The decisions are in [docs/adr/](docs/adr/README.md). [ADR-0000](docs/adr/0000-foundations.md) states the rules that hold the design together.

## License

Apache-2.0.

# ADR-1000: Write direction

- **Status:** Accepted
- **Related:** [ADR-0000](0000-foundations.md), [ADR-0701](0701-product-design-and-discovery.md)
- **Decides:** The server shows plaintext only on hover until Zed gives a write hook that fails closed and keeps plaintext out of its session store.

## Context

[ADR-0000](0000-foundations.md) puts no plaintext on disk. A user who edits a SOPS file in Zed needs plaintext in a buffer and ciphertext in the file.

The research in [zed-save-path.md](../product/zed-save-path.md) and [sops-extensions-for-zed.md](../product/sops-extensions-for-zed.md) shows what Zed gives a server and an extension:

- Zed does not send `textDocument/willSaveWaitUntil`. No extension hook sees a save or the content of a file.
- Format on save runs a language server before the write, but it fails open. An error or a timeout of 5 seconds writes the buffer as it is. Autosave after a delay, `save without format`, git staging, an LSP rename, and `save as` skip the formatter.
- Zed writes the text of each dirty buffer into its SQLite database by default. A buffer that holds decrypted text is dirty, so the plaintext reaches the disk with no save. A repo cannot turn this off.

## Decision drivers

1. **No plaintext on disk.** This includes a sidecar, `TMPDIR`, swap, and the session store of Zed.
2. **Fail closed.** No error, timeout, or crash writes plaintext.
3. **No second implementation of SOPS.**
4. **Default settings.** The design is safe with the default settings of Zed and of the OS.
5. **Edit in Zed.** A user changes a value inside Zed.

## Considered options

| Option | 1 No plaintext on disk | 2 Fail closed | 3 No second SOPS | 4 Default settings | 5 Edit in Zed | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| **Hover shows the plaintext, the buffer keeps the ciphertext, and the server writes nothing** | **met** | **met. Nothing to fail** | **met** | **met** | **unmet** | **Chosen. It is the only option that meets drivers 1, 2, and 4** |
| Decrypt into the buffer with `workspace/applyEdit`, and write nothing | unmet. The session store keeps the dirty buffer | met | met | unmet | unmet. A save writes plaintext | Rejected on drivers 1 and 4 |
| A language server formatter that encrypts the buffer on save | unmet. The session store, and every save path that skips format | unmet. An error or a timeout saves plaintext | met | unmet | met | Rejected on drivers 1 and 2 |
| Re-encrypt the file on `didSave` | unmet. Plaintext is on disk until the server runs | unmet. A crash leaves plaintext | met | unmet | met | Rejected on drivers 1 and 2 |
| A plaintext sidecar in the worktree, as `meesk/zed-sops` does | unmet. The sidecar, `TMPDIR`, and the session store | unmet. A crash leaves the sidecar, and git can stage it | met | unmet | met | Rejected on drivers 1 and 2 |
| A sidecar in `XDG_RUNTIME_DIR`, opened with `window/showDocument` | unmet. Swap and the session store | unmet. A crash leaves it until reboot | met | unmet. macOS and Windows have no such tmpfs | met | Rejected on drivers 1, 2, and 4 |
| A FIFO in place of a sidecar | unmet. The session store | unmet. Zed also reads and scans the path | met | unmet | met | Rejected on drivers 1 and 2 |
| A FUSE mount that shows decrypted files | unmet. The session store | met | met | unmet. It needs a daemon, macFUSE, or WinFsp | met | Rejected on drivers 1 and 4 |
| `sops edit` with `SOPS_EDITOR` set to `zed --wait` | unmet. `sops` writes a file in `TMPDIR`, and the session store | met | met | unmet. [zed#54203](https://github.com/zed-industries/zed/issues/54203) breaks `--wait` | met | Rejected on drivers 1 and 4 |
| Decrypt in the WebAssembly extension | met | met | unmet | met | unmet | Rejected on driver 3, per [ADR-0000](0000-foundations.md) |

Sources:

- Every claim about Zed and SOPS: [zed-save-path.md](../product/zed-save-path.md), as of 2026-12-04.
- Every claim about other extensions, upstream threads, and other editors: [sops-extensions-for-zed.md](../product/sops-extensions-for-zed.md), as of 2026-12-04.

## Decision

The server decrypts a value for a hover and returns it in that response. It sends no `workspace/applyEdit`, writes no file, and offers no formatter.

**The write direction needs two things from Zed:**

| Need | Why |
| --- | --- |
| A write hook that runs on every save path, and that stops the save when it fails or times out | Drivers 1 and 2. `willSaveWaitUntil` meets this only if Zed runs it on autosave, git staging, rename, and `save as`, and aborts the save on an error |
| A way to keep a buffer out of the session store | Driver 1. A dirty plaintext buffer otherwise reaches the SQLite database of Zed |

A hook that transforms the read and the write of a file meets both. The buffer then holds plaintext, the file holds ciphertext, and the buffer is clean after a save. [`FileSystemProvider`](https://code.visualstudio.com/api/references/vscode-api#FileSystemProvider) in VS Code and [`BufWriteCmd`](https://vimhelp.org/autocmd.txt.html#BufWriteCmd) in Vim work this way.

**A write direction re-encrypts with no plaintext on disk.** It runs `sops set --value-stdin` on a copy of the ciphertext for each changed value, so the data key and the unchanged values stay. A change that `sops set` cannot express goes through `sops encrypt --filename-override` on stdin. It never runs `sops edit`, because that writes plaintext to `TMPDIR`.

## Consequences

- A user reads a value in Zed and changes it with `sops edit` or `sops set` in a terminal.
- The server stays small. It has no state to lose on a crash.
- Every SOPS extension for Zed that edits in place puts plaintext on disk. This project does not compete with them on that feature.
- A change in Zed reopens this ADR. The research has a date, so a reader can tell when to read the Zed source again.

## Rules

- The server sends no `workspace/applyEdit` that puts plaintext into a buffer.
- The server writes no file, and runs no `sops` subcommand that writes plaintext to disk.
- The server offers no formatter and no code action that encrypts or decrypts.
- A write direction needs a write hook in Zed that fails closed on every save path.
- A write direction needs a way to keep a plaintext buffer out of the session store of Zed.

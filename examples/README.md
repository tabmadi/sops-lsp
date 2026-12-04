# Examples

An encrypted file in each text format of SOPS, to try the extension and to test the server.

| File | Format | Zed language |
| --- | --- | --- |
| `secrets.yaml` | YAML | `YAML` |
| `secrets.json` | JSON | `JSON` |
| `.env` | dotenv | `Env` |
| `secrets.ini` | INI | `ini`, from the INI extension of Zed |

Each file holds the same made-up values, such as the password `hunter2`.

## The test key

`age-key.txt` is an age key for these files only. It is in git on purpose, so anyone can decrypt the examples. It protects no real secret. `.gitleaksignore` allows its two lines, and no other key may enter the repo.

`.sops.yaml` encrypts every file of this folder to that key.

## Try it in Zed

1. Start Zed from the dev shell: `nix develop --command zed .`. Arch Linux and nixpkgs name the command `zeditor`.
2. Install the dev extension, per the README.
3. Open a file in `examples/` and hover an encrypted value. The hover shows the plaintext. A line of the SOPS metadata shows nothing.

The dev shell sets all that the extension needs:

- `sops` from `flake.nix`.
- A `sops-lsp` that builds the server of the checkout and runs it, so the extension runs the current source with no install.
- `SOPS_AGE_KEY_CMD`, which gives `sops` the test key in addition to the keys of the user.

Zed takes the environment of the terminal that starts it, so start it from the dev shell as in step 1.

## Change an example

Run `sops edit` in the dev shell, which has the key:

```sh
sops edit examples/secrets.yaml
```

`tests/examples.rs` reads these files. A change to a value or a key name changes the test too.

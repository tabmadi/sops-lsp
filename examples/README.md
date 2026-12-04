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

1. Start Zed from the dev shell with the key: `SOPS_AGE_KEY_FILE=$PWD/examples/age-key.txt nix develop --command zed examples`.
2. Install the dev extension, per the README.
3. Open a file and hover an encrypted value. The hover shows the plaintext. A line of the SOPS metadata shows nothing.

## Change an example

Run `sops edit` with the key, from this folder:

```sh
SOPS_AGE_KEY_FILE=age-key.txt sops edit secrets.yaml
```

`tests/examples.rs` reads these files. A change to a value or a key name changes the test too.

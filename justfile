# Every task, per ADR-0103. A recipe that calls a tool runs only inside the dev shell of flake.nix.

set shell := ["bash", "-euo", "pipefail", "-c"]

import? 'template/justfile'

# List the recipes
default:
    @just --list

# Build the dev shell and install the git hooks
setup:
    nix develop --command true

# Apply every formatter
format: in-shell
    cargo fmt
    cargo fmt --manifest-path editors/zed/Cargo.toml
    rumdl check --fix .
    nixfmt $(git ls-files '*.nix')
    dprint fmt
    just --fmt

# Prose, comments, and ADRs, per ADR-0001
lint-prose: in-shell
    tabkit check

# Markdown structure and formatting, per ADR-0001
lint-md: in-shell
    rumdl check .

# Scan the working tree for committed secrets
lint-secrets: in-shell
    gitleaks dir . --no-banner

# JSON, JSONC, TOML, and YAML format, per ADR-0104
lint-data: in-shell
    dprint check

# Nix format, per ADR-0104
lint-nix: in-shell
    nixfmt --check $(git ls-files '*.nix')

# justfile format, per ADR-0104
lint-just:
    just --fmt --check

# rustfmt and clippy on the server and on the Zed extension, with its wasm target
lint-rust: in-shell
    cargo fmt --check
    cargo fmt --check --manifest-path editors/zed/Cargo.toml
    cargo clippy --all-targets -- -D warnings
    cargo clippy --manifest-path editors/zed/Cargo.toml --target wasm32-wasip2 -- -D warnings

# Run every linter
lint: lint-rust lint-prose lint-md lint-secrets lint-data lint-nix lint-just

# Run the tests
test: in-shell
    cargo test

# Build the server binary, as released
build: in-shell
    cargo build --release

# Build and package every release asset, per ADR-0110. The release workflow runs it
release-assets: in-shell
    for target in x86_64-unknown-linux-musl aarch64-unknown-linux-musl x86_64-apple-darwin aarch64-apple-darwin; do just release-asset "$target"; done

# Build and package one release asset. An asset that refers to the Nix store fails, because it cannot run without Nix
release-asset target: in-shell
    cargo zigbuild --release --target {{ target }}
    ! grep -q /nix/store "target/{{ target }}/release/sops-lsp"
    tar -czf "sops-lsp-{{ target }}.tar.gz" -C "target/{{ target }}/release" sops-lsp

# Publish the release of a tag with every asset in this folder. The release workflow runs it
release-publish tag=env("GITHUB_REF_NAME"):
    gh release create "{{ tag }}" --title "{{ tag }}" --generate-notes sops-lsp-*.tar.gz

# Build the Zed extension, as Zed compiles it on install
build-extension: in-shell
    cargo build --manifest-path editors/zed/Cargo.toml --target wasm32-wasip2 --release

# The fast gate: run it before you finish a change
check: lint test

# Run exactly what CI runs: every check of flake.nix, in the Nix sandbox
ci:
    nix flake check --print-build-logs --max-jobs auto

# Push what CI built to the binary cache, per ADR-0101. Without NIX_CACHE_URL it does nothing
cache-push: in-shell
    nix-cache-push

# Make the labels of the forge match .github/labels.yml, per ADR-0101. It deletes every other label
labels: in-shell
    tabkit-labels --prune

# Run Renovate over this repository, per ADR-0102. The renovate workflow calls it
ci-renovate: in-shell
    nix run --inputs-from . nixpkgs#renovate

# Write the files that follow a dependency change, per ADR-0102. This repo has none
deps-sync:
    @true

# Pin the template that this repo came from to one commit, per ADR-0102
template-pin rev: in-shell
    tabkit-template pin {{ rev }}

# List each shared file that differs from the pinned template, per ADR-0102
template-drift: in-shell
    tabkit-template drift

# Copy each shared file that differs from the pinned template, per ADR-0102
template-sync: in-shell
    tabkit-template sync

[private]
in-shell:
    @test -n "${IN_NIX_SHELL:-}" || { echo "Enter the dev shell first: run nix develop, or allow direnv." >&2; exit 1; }

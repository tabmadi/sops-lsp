# The toolchain, the git hooks, the checks, and the release assets, per ADR-0100 and ADR-0110.
{
  description = "A language server for SOPS-encrypted files, and the Zed extension that starts it";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-parts = {
      url = "github:hercules-ci/flake-parts";
      inputs.nixpkgs-lib.follows = "nixpkgs";
    };
    # A new version is a new tag here.
    tabkit = {
      url = "github:tabmadi/tabkit/v0.32.0";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.flake-parts.follows = "flake-parts";
      # Only the own checks of tabkit read this input, so it adds no second nixpkgs here.
      inputs.nixos-stable.follows = "nixpkgs";
    };
    # The template that this repo came from, per ADR-0102. It is not a flake, and flake.lock pins its commit.
    template = {
      url = "github:tabmadi/github-project-template";
      flake = false;
    };
    # The Rust pin, per ADR-0110: flake.lock fixes which stable release `latest` is.
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{ flake-parts, tabkit, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      imports = [ tabkit.flakeModules.default ];

      perSystem =
        { pkgs, lib, ... }:
        let
          # The release assets, per ADR-0110. cargo-zigbuild links all four on Linux. A Linux asset is a static musl
          # binary, and a macOS asset links only the libraries in /usr/lib, so each runs on a machine without Nix.
          releaseTargets = [
            "x86_64-unknown-linux-musl"
            "aarch64-unknown-linux-musl"
            "x86_64-apple-darwin"
            "aarch64-apple-darwin"
          ];
          # The Zed extension compiles to wasm32-wasip2.
          rust = (inputs.rust-overlay.lib.mkRustBin { } pkgs).stable.latest.default.override {
            targets = [ "wasm32-wasip2" ] ++ releaseTargets;
          };
          rustPlatform = pkgs.makeRustPlatform {
            cargo = rust;
            rustc = rust;
          };
          cargoToml = fromTOML (builtins.readFile ./Cargo.toml);

          # The extension prefers a sops-lsp on PATH. In the dev shell, this one builds the server of the
          # checkout and runs it, so Zed always runs the current source. cargo writes to stderr, so stdout
          # stays the LSP channel.
          devServer = pkgs.writeShellApplication {
            name = "sops-lsp";
            runtimeInputs = [
              rust
              pkgs.gitMinimal
            ];
            text = ''
              root=$(git rev-parse --show-toplevel)
              cargo build --release --quiet --manifest-path "$root/Cargo.toml"
              exec "$root/target/release/sops-lsp" "$@"
            '';
          };

          server = rustPlatform.buildRustPackage {
            pname = "sops-lsp";
            inherit (cargoToml.package) version;
            src = lib.fileset.toSource {
              root = ./.;
              fileset = lib.fileset.unions [
                ./Cargo.toml
                ./Cargo.lock
                ./src
                ./tests
                ./examples
              ];
            };
            cargoLock.lockFile = ./Cargo.lock;
            nativeCheckInputs = [ pkgs.sops ];
            meta.mainProgram = "sops-lsp";
          };

          # The extension compiles to wasm32-wasip2, as Zed builds it.
          extension = rustPlatform.buildRustPackage {
            pname = "sops-lsp-zed";
            version = "0.0.0";
            src = ./editors/zed;
            cargoLock.lockFile = ./editors/zed/Cargo.lock;
            buildPhase = ''
              cargo fmt --check
              cargo clippy --target wasm32-wasip2 --locked --offline -- -D warnings
              cargo build --target wasm32-wasip2 --release --locked --offline
            '';
            doCheck = false;
            installPhase = "touch $out";
          };
        in
        {
          packages.default = server;

          tabkit = {
            packages = [
              rust
              pkgs.rust-analyzer
              pkgs.sops
              pkgs.cargo-zigbuild
              pkgs.zig
              devServer
            ];
            # The test key of examples/, per examples/README.md. sops adds it to the keys of the user, so a
            # real key still works. `sh` finds the checkout from the folder of the file that sops opens.
            env.SOPS_AGE_KEY_CMD = ''sh -c "cat \"$(git rev-parse --show-toplevel)/examples/age-key.txt\""'';
            compiler = true;
            hooks.rust = {
              name = "cargo fmt";
              entry = "${pkgs.writeShellScript "cargo-fmt-check" ''
                export PATH=${rust}/bin:$PATH
                cargo fmt --check
                cargo fmt --check --manifest-path editors/zed/Cargo.toml
              ''}";
              files = "\\.rs$";
              pass_filenames = false;
            };
          };

          checks = {
            build = server;
            inherit extension;
            lint-rust = server.overrideAttrs (_: {
              pname = "lint-rust";
              buildPhase = ''
                cargo fmt --check
                cargo clippy --all-targets --locked --offline -- -D warnings
              '';
              doCheck = false;
              installPhase = "touch $out";
            });
          };
        };
    };
}

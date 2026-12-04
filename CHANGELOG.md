# Changelog

## v2026.12.0 - 2026-12-04
#### Features
- read the dotenv and INI formats of SOPS - (b2557e3) - Tab
- configure the sops binary through initialization options - (f278c1d) - Tab
- show decrypted values on hover - (78707cd) - Tab
- add the language server and its Zed extension - (dc34d58) - Tab
#### Bug Fixes
- download the server release of the same version as the extension - (278034c) - Tab
- stop marking encrypted files with a diagnostic - (d10ff69) - Tab
- expand a leading tilde in the configured sops path - (470b984) - Tab
- span the first line so the marker is visible - (a0a51dd) - Tab
#### Documentation
- name the zeditor command and the INI extension in the setup steps - (0a346e4) - Tab
- keep each option in one ADR, the architecture in ADR-0000 and the save path in ADR-1000 - (37a195e) - Tab
- record the write direction options and the Zed research - (cc60fb5) - Tab
#### Tests
- add an encrypted example in each SOPS format, with a test key - (ae47d20) - Tab
#### Build
- give the dev shell sops, the test key, and a server that runs the checkout - (d9513ec) - Tab
- pin Rust in flake.nix and build every release asset in Nix - (f67dcd1) - Tab
- move sops-lsp to Nix with the rust-toolchain pin - (5fd62e5) - Tab
#### Chore
- add the Zed project settings and drop the unused template files - (ac00c68) - Tab
- update to template f8ae615, which registers ADR-0800 - (ed805d3) - Tab
- update to template, which drops ADR-0301 - (1c2f248) - Tab
- update to template 7e3fa02 - (a0d7552) - Tab
- ignore the extension wasm Zed writes into the tree - (53d1e03) - Tab
- scaffold from the project template - (2132cbb) - Tab



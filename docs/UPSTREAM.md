# Upstream and third-party notices

AxtDesk is derived from the RustDesk client repository:

- Project: <https://github.com/rustdesk/rustdesk>
- Source baseline: `805b5a5a23b6a38fdd176ce0d1cd242c8053321b`
- Shared `hbb_common` baseline: `4aa4ed26519b15ede45ca3fa5b955c687b4cd3ae`

Copyright and license notices in upstream source files are retained. The main project is licensed under AGPL-3.0; see [LICENSE](../LICENSE). Network use of a modified program may create source-disclosure obligations under AGPL-3.0. Review the license for your distribution and deployment model.

The Android source includes third-party projects under `vendor/`. Their license files and copyright notices are kept with those projects. The pinned `libsodium-sys` source includes Apache-2.0 and MIT license texts. The hardware codec source retains its upstream notices. Additional Rust and Flutter dependencies have their own licenses; consult their package manifests and published license metadata.

The hardware codec's required `vendor/hwcodec/externals` sources are included as ordinary files in this snapshot, so this repository does not require initializing nested Git submodules. The PEM private key under `libs/hbb_common/tests/data/` is a test fixture used only by local WebSocket tests; it is not a production credential and must never be used to secure a deployed service.

AxtDesk is an independent community modification and is not an official RustDesk release. Product names and trademarks remain with their respective owners.

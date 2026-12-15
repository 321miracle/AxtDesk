# Building AxtDesk

AxtDesk uses the RustDesk build system with additional native media and Flutter changes. A successful package build proves that the project compiles; it does not prove a specific remote resolution or frame rate.

## Source baseline

- RustDesk client: `805b5a5a23b6a38fdd176ce0d1cd242c8053321b`
- `hbb_common`: `4aa4ed26519b15ede45ca3fa5b955c687b4cd3ae`
- The modified `hbb_common` source is vendored under `libs/hbb_common`.
- Android-specific Rust, Flutter, and dependency build fixes are included in the same source tree.

This repository intentionally omits local SDK paths, release keys, and generated native binaries.

## Windows

Use Windows 10/11 x64 with the Rust MSVC toolchain, Visual Studio C++ build tools, Python 3, Flutter/Dart, Git, and the native libraries required by the upstream RustDesk build guide. Follow the [RustDesk Windows build documentation](https://rustdesk.com/docs/en/dev/build/) for the supported toolchain and vcpkg setup.

From the repository root, set the product name and, if applicable, your own rendezvous server address and its public key:

```powershell
$env:AXT_RUSTDESK_APP_NAME = "AxtDesk 4K"
$env:AXT_RENDEZVOUS_SERVER = "your-server.example"
$env:AXT_RENDEZVOUS_PUBLIC_KEY = "your-server-public-key"
python .\build.py --portable --flutter --skip-portable-pack --hwcodec
```

The server address and public key are optional build settings. They are not committed here. Never provide a server private key.

## Android

Use Android Studio command-line tools, Android SDK/NDK, JDK, Flutter/Dart, Rust, and the Android Rust target. This build contains changes for Android cross-compilation and pinned local vendor sources; the generated signing key and `key.properties` file must stay outside version control.

The Android build has two stages:

1. Build the Rust core for the target Android ABI and place the resulting shared library in the Android JNI library directory.
2. Fetch the locked Flutter packages and build the APK for the same ABI.

The native stage must use the toolchain versions required by the RustDesk Android build guide and target `aarch64-linux-android` for `arm64-v8a`. Then, from the Flutter directory:

```shell
flutter pub get --enforce-lockfile
flutter build apk --release --target-platform android-arm64 --split-per-abi
```

For another architecture, build and package the matching Rust library and Flutter ABI together. A release APK signed with a different key cannot update an existing installation signed by the AxtDesk release key; keep any signing key private and backed up.

See the [upstream Android CI workflow](https://github.com/rustdesk/rustdesk/blob/805b5a5a23b6a38fdd176ce0d1cd242c8053321b/.github/workflows/flutter-build.yml) for the full native dependency and NDK setup.

## Local-only settings

Keep machine-specific SDK paths in Android `local.properties`, release credentials in Android `key.properties` and a local keystore, and custom environment overrides in your shell or a private local environment file. These files are ignored by Git. Do not commit API keys, private server keys, passwords, signing material, or user configuration.

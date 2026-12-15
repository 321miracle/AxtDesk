# AxtDesk

AxtDesk is an experimental RustDesk-based remote desktop client for Windows and Android. It explores higher-quality desktop streaming, native 4K capture paths, and configurable high-refresh-rate video.

[中文说明](README.zh-CN.md) · [Build guide](docs/BUILDING.md) · [Validation notes](docs/VALIDATION.md) · [Upstream and licenses](docs/UPSTREAM.md)

## What is included

This repository contains one shared client codebase for both platforms:

- Rust and C/C++ capture, codec, transport, and video-quality code
- Flutter desktop and Android user interfaces
- Android packaging configuration and the source dependencies needed by this build
- Shared hbb_common source, including the AxtDesk configuration and frame-rate changes

The Android checkout is used as the base because it contains the shared Windows/Android client changes plus the Android-specific build fixes. The modified hbb_common code is included directly, so this snapshot does not depend on a local checkout or an unpublished submodule revision.

This repository contains client source code only. It does not contain RustDesk server deployment files, server private keys, release signing keys, local SDK paths, APKs, or Windows installers.

## Experimental video features

AxtDesk raises the requested custom frame-rate ceiling to 144 FPS and adds 30/45/60 FPS high-quality presets. The ceiling describes a client request; it does not mean that a computer can encode, transmit, and decode 144 frames every second.

A 4K session requires the controlled computer to provide a real 3840×2160 display source. Increasing the quality percentage changes the bitrate budget; it does not turn a 1080p source into 4K. Actual resolution, frame rate, and image quality depend on the display driver, GPU encoder, receiving device, and network.

## Build

See docs/BUILDING.md for prerequisites and platform notes. Release signing credentials and machine-specific SDK settings belong in local, ignored files. To connect builds to a private rendezvous server, provide its address and public key through the documented build-time environment variables; never put the server's private key in this repository.

## Validation

The changes have been compiled and exercised on the development machines described in docs/VALIDATION.md. Those checks do not establish 4K/144 FPS end-to-end performance. In particular, a local 4K capture check is not proof that a remote peer received a 4K stream.

## License

AxtDesk is based on RustDesk (https://github.com/rustdesk/rustdesk) and is distributed under the GNU Affero General Public License version 3.0 (AGPL-3.0). See LICENSE and docs/UPSTREAM.md. Third-party components retain their own licenses.

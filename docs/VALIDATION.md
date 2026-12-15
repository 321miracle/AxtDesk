# Validation status

This document separates code and packaging checks from real remote-session performance.

## Verified on the development machines

- Windows custom client `1.5.3-axt4k.2` was built and installed. The installed native core matched the build manifest.
- The Android ARM64 package was rebuilt after fixing Flutter plugin registration and installed on a REDMI Turbo 4 running Android 15.
- The repaired Android app passed three cold-start checks with its home UI visible.
- A 30-minute desktop session was recorded at 2240×1400.
- The development Windows machine's local virtual display and local capture were verified at 3840×2160.

## Not established

- A complete remote session delivering 3840×2160 to the receiving client was not independently verified in the last recorded checks.
- A stable 4K144 remote stream was not established.
- The 144 FPS value is a configurable request ceiling, not a measured encode/transmit/decode rate.
- The Android cold-start check is not an Android 4K performance test.
- Local display mode and local screenshot dimensions do not prove what a remote peer received.

For a meaningful end-to-end result, record the receiver's quality monitor during a real session: received resolution, codec, actual FPS, bitrate, RTT, and packet loss. Include source and receiver hardware and the network path. Retest after changing display modes, client builds, codecs, or network conditions.

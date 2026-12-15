# AxtDesk

AxtDesk 是基于 RustDesk 二次开发的 Windows / Android 远程桌面客户端试验项目，重点探索高画质桌面传输、原生 4K 采集路径和可配置的高刷新率视频。

本仓库包含同一套 Windows / Android 客户端源码：Rust 与 C/C++ 采集、编解码、传输代码，Flutter 桌面和 Android 界面，Android 构建配置，以及本次构建所需的源码依赖。共享的 hbb_common 修改也已并入仓库，不依赖本机未公开的子模块改动。

本仓库只包含客户端源码，不包含 RustDesk 服务端部署文件、服务端私钥、APK、Windows 安装包、签名密钥或本机 SDK 路径。

## 画质与帧率

客户端把自定义帧率请求上限提高到 144 FPS，并增加 30/45/60 FPS 高画质档。144 FPS 是客户端可以请求的上限，不代表任何电脑都能实际编码、传输并解码 144 帧。

真正的 4K 需要被控电脑提供实际 3840×2160 显示源。画质百分比调整的是码率预算，不能把 1080P 信号变成 4K。最终效果取决于显示驱动、GPU 编码、接收设备和网络。

英文项目介绍见 README.md，构建说明见 docs/BUILDING.md，验证范围见 docs/VALIDATION.md，上游来源与许可见 docs/UPSTREAM.md。

本项目基于 RustDesk，按 GNU Affero GPL v3（AGPL-3.0）发布。详见 LICENSE。

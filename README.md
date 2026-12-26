# horizonCE

<!-- horizonce-version: 1.1.0 -->

<p align="center">
  <b>Minecraft: Java Edition 启动器 · 中文本地化分支</b><br>
  基于上游 <a href="https://github.com/horizon-rust/horizon">Horizon</a> 的 Rust 源码，界面与游戏默认中文。
</p>

<p align="center">
  <a href="https://github.com/longxu2024-oss/horizon-cn/releases/latest">
    <img src="https://img.shields.io/badge/%E4%B8%8B%E8%BD%BD-horizonCE%20for%20Windows%20x64-2ea44f?style=for-the-badge&logo=windows&logoColor=white" alt="下载 horizonCE for Windows x64" height="56">
  </a>
</p>

<p align="center">
  <sub>点上面的按钮进 Releases，下载 <code>horizon-launcher.exe</code>，双击即可。启动器会自己看有没有新版本。</sub>
</p>

## 这是什么

horizonCE 是 [Horizon](https://github.com/horizon-rust/horizon) 的中文分支：用 Rust 重写的 Minecraft: Java Edition 客户端，
可以直接打开你现有的存档、连原版服务器。和上游相比，这个分支只做两件事——**把中文补齐**、**让启动器更好用**。

- **默认中文**：启动器界面中文，游戏第一次启动也直接是中文（`options.txt` 写 `lang:zh_cn`，你在游戏里改过就保留你的选择）。
- **语言资源自带**：机器上没装过 Minecraft 也不会只剩英文——启动器会自己从 Mojang 取语言文件，游戏里的语言列表有全部选项。
- **崩溃分析**：从崩溃报告与启动日志指出最可能的原因和出问题的模组，可一键禁用疑似模组。
- **自动 Java**：实例指定的 Java 不可用或版本不符时自动回退，需要时下载 Mojang 运行时。
- **自己的更新**：启动时读本页顶部的版本号，比本机新就问你一句，同意后多线程分段从 GitHub 下载并替换自己
  （带 gh-proxy 一类的 GitHub 加速镜像，国内也能拉得动）。
- **没有社群与赞助入口**：官网按钮指向本仓库。

## 你需要什么

- **自己的一份 Minecraft: Java Edition**。horizonCE 不带任何 Mojang 的文件：它会从你买的那份游戏里生成，
  所以先安装 26.3 并启动一次。
- **Windows x64**（其他平台的构建沿用上游，见下方原文）。

## 自己编译

```sh
cd launcher
cargo build --release
```

Windows 产物在 `launcher/target/release/horizon-launcher.exe`。也可以用
[`.github/workflows/windows-exe.yml`](.github/workflows/windows-exe.yml)：它在 GitHub 的 Windows 运行器上编译，
把 EXE 挂到一个 Release 上，并让「最新版」指向它，本启动器的自动更新就是从这里下载的。

## 发布新版本

1. 改 `launcher/Cargo.toml` 的 `version`；
2. 改本文件顶部的 `<!-- horizonce-version: X.Y.Z -->`（启动器读的就是这一行）；
3. 推送到 `build-windows-exe` 分支，等 Actions 编译完。

---

<details>
<summary><b>上游 Horizon 的 README 原文（保留，用于致谢与许可证说明）</b></summary>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/readme/title-dark.png">
    <img src="docs/media/readme/title-light.png" alt="Horizon" width="320">
  </picture>
</p>

<p align="center">
  <b>Minecraft 26.3, rewritten from scratch in Rust.</b><br>
  Play on existing worlds and servers.
</p>

<h2 align="center">What you get</h2>

- **Vanilla Minecraft:** survival, creative and hardcore in every dimension, with the same terrain, mobs, villagers and redstone. Your saves open as they are.
- **Multiplayer:** play on vanilla and Horizon servers or over LAN, or share your world with friends by invite code. You can [host a server](https://playhorizon.dev/docs/hosting) too.
- **Mods:** Horizon's own mod system, with mods like zoom and a minimap, and shader packs. Browse the [catalogue](https://playhorizon.dev/mods) or [make a mod](https://playhorizon.dev/docs/make-a-mod).
- **Beyond vanilla:** terrain up to 1,024 chunks away, HDR, controller support, graphics presets and dynamic lights.
- **Dedicated server:** Server software for high performance, low memory usage, and near instant startup. See [the server benchmark](docs/performance/server-benchmarks.md).

<h2 align="center">What you need</h2>

- **Your own copy of Minecraft: Java Edition.** Horizon ships no Minecraft files. It builds them from the game you bought, so install version 26.3 and start it once.
- **Windows, macOS or Linux:** Windows on x64 or ARM64, macOS 12 or later, Linux on x86-64.

<h2 align="center">Made by the Horizon Team</h2>

<p align="center">
  <a href="https://github.com/horizon-rust/horizon/graphs/contributors">Everyone who has contributed to Horizon</a>
</p>

<p align="center">
  <a href="docs/native-client.md#run-from-a-checkout"><b>Build guide</b></a> ·
  <a href="docs/README.md"><b>Developer docs</b></a> ·
  <a href="CONTRIBUTING.md"><b>Contributing</b></a> ·
  <a href="GOVERNANCE.md"><b>Governance</b></a>
</p>

<sub>Horizon is released under the [GNU LGPL, version 3 or later](LICENSE), for the project's original work. Code merged before the move from MIT stays available under the [MIT licence](LICENSES/MIT.txt). Dependencies keep their own licences, see the [notices](THIRD_PARTY_NOTICES.md). Founded by [Ludovic Marie](https://lu4ovic.com) and built by the Horizon Team and [its contributors](https://github.com/horizon-rust/horizon/graphs/contributors) (GitLab period: [credits](docs/gitlab-period-credits.md)).</sub>

<sub>NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT. Minecraft is a trademark of Mojang Synergies AB; its code and assets belong to Mojang and Microsoft under the [Minecraft EULA](https://www.minecraft.net/en-us/eula).</sub>

</details>

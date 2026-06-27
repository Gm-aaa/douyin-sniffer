# Douyin Sniffer (抖音媒体直连嗅探器)

A high-performance command-line utility written in Rust that extracts the direct media stream URL (MP4 CDN link) and video title from any Douyin (抖音) page. It works by launching a headless browser and inspecting the React Fiber state of the xgplayer player node.

这是一个使用 Rust 开发的高性能命令行工具，专门用于提取任意抖音（Douyin）分享链接中的**无水印直连媒体流地址（MP4 CDN 链接）**和**视频标题**。它通过运行 Headless Chrome，深入解析 xgplayer 播放器节点的 React Fiber 属性树，从而稳定、准确地抓取数据。

---

## Features (功能特性)

- **Headless Chrome Automation**: Automatically launches a headless Chrome/Chromium instance, bypassing standard anti-scraping checks.
- **React Fiber Parsing**: Directly inspects the internal React Fiber/Props state tree (`__reactFiber...` or `__reactProps...`) of the `xgplayer` player, bypassing complex page obfuscation.
- **Watermark Removal**: Automatically strips watermarks by replacing the `playwm` query parameter with `play` in aweme play URLs.
- **Format-Friendly Output**: Outputs the video title on the first line and the direct play URL on the second line. Perfect for shell pipes, `yt-dlp`, or custom download managers.
- **Native Integration**: Specially designed to power the [DMS Media Downloader](https://github.com/hthienloc/dms-media-downloader) plugin.

---

## Requirements (依赖要求)

1. **Rust / Cargo**: Required for compilation.
2. **Chrome or Chromium**: Must be installed on your system (e.g., `/usr/bin/google-chrome` or `/usr/bin/chromium`), as the tool uses the `headless_chrome` crate to drive the browser.

---

## Installation & Compilation (编译与安装)

Clone the repository and build using Cargo:

```sh
git clone https://github.com/Gm-aaa/douyin-sniffer.git
cd douyin-sniffer
cargo build --release
```

The compiled binary will be located at:
`target/release/douyin-sniffer`

---

## Usage (使用说明)

### Command Line (命令行使用)

Provide the Douyin video page URL as the first argument:

```sh
./target/release/douyin-sniffer "https://www.douyin.com/video/7382103847291023847"
```

### Output Example (输出示例)

On success, it prints the title and URL to standard output:

```text
这届小奶猫实在是太萌了！
https://v3-dy-y.byteoversea.com/aweme/v1/play/?video_id=v0200fg10000cno...
```

If it fails to extract the media link within 10 seconds, it will print an error to `stderr` and exit with code `1`.

---

## DMS Media Downloader Integration (集成至 DMS 媒体下载插件)

To integrate this sniffer into your **DankMaterialShell Media Downloader** plugin:

1. Compile the sniffer:
   ```sh
   cd /path/to/douyin-sniffer
   cargo build --release
   ```

2. Create a symlink named `douyin-sniffer` in your `mediaDownloader` plugin folder pointing to the compiled binary:
   ```sh
   ln -sf /path/to/douyin-sniffer/target/release/douyin-sniffer ~/.config/DankMaterialShell/plugins/mediaDownloader/douyin-sniffer
   ```

3. The QML component ([MediaDownloader.qml](file:///home/gmaaa/.config/DankMaterialShell/plugins/mediaDownloader/MediaDownloader.qml)) will automatically use it whenever a Douyin link is pasted.

---

## License (许可证书)

MIT

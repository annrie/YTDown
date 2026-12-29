<p align="center">
  <img src="src-tauri/icons/icon.png" width="128" alt="YTDown icon" />
</p>

<h1 align="center">YTDown</h1>

<p align="center">
  A native desktop app for downloading videos, audio, and images from the web.<br/>
  Built with <strong>Tauri v2</strong> + <strong>Vue 3</strong> + <strong>yt-dlp</strong>.
</p>

<div align="center">
  <!-- License -->
  <a href="LICENSE">
    <img src="https://img.shields.io/github/license/annrie/YTDown.svg" alt="License">
  </a>
  <!-- Latest release -->
  <a href="https://github.com/annrie/YTDown/releases/latest">
    <img src="https://img.shields.io/github/v/release/annrie/YTDown.svg" alt="Latest release">
  </a>
  <!-- Downloads total -->
  <a href="https://github.com/annrie/YTDown/releases">
    <img src="https://img.shields.io/github/downloads/annrie/YTDown/total.svg" alt="Total downloads">
  </a>
  <!-- Downloads latest release -->
  <a href="https://github.com/annrie/YTDown/releases/latest">
    <img src="https://img.shields.io/github/downloads/annrie/YTDown/latest/total.svg" alt="Latest release downloads">
  </a>
  <!-- Stars -->
  <a href="https://github.com/annrie/YTDown/stargazers">
    <img src="https://img.shields.io/github/stars/annrie/YTDown.svg" alt="Stars">
  </a>
</div>

<p align="center">
  <a href="#features">Features</a> · <a href="#installation">Installation</a> · <a href="#build-from-source">Build</a> · <a href="#日本語">日本語</a>
</p>

<p align="center">
  <img src="docs/images/main.png" alt="YTDown download dialog showing the thumbnail, title, and subtitle languages of a video" width="760" /><br/>
  <sub>Video shown / 表示中の動画: <a href="https://peach.blender.org/">Big Buck Bunny</a> © Blender Foundation, <a href="https://creativecommons.org/licenses/by/3.0/">CC BY 3.0</a></sub>
</p>

---

## Features

### 🌐 One-Click Browser Capture <sup>macOS only</sup>

> **Grab the URL directly from your browser — no copy-paste needed.**

Click the **globe icon** ( <img src="https://api.iconify.design/mdi/web.svg?color=%23007aff" width="18" align="center" /> ) next to the URL bar to instantly capture the URL from the frontmost tab of your browser.

**Supported browsers:** Safari, Chrome, Brave, Arc, Edge, Vivaldi, Opera, Firefox, Biscuit

> [!NOTE]
> This feature uses macOS-native APIs (AppleScript / CoreGraphics) and is **available on macOS only**. On Windows and Linux, please enter URLs manually or paste from the clipboard.

### Video & Audio

- **Multi-site support** — YouTube, Vimeo, Twitter/X, and [1000+ sites](https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md) via yt-dlp
- **Video & Audio** — Download as MP4, MKV, WebM, MP3, FLAC, M4A, WAV, and more
- **Quality selection** — Choose from Best, 4K, 1080p, 720p, 480p
- **Playlist support** — Download entire playlists with parallel processing
- **Batch download** — Paste multiple URLs at once
- **URL drag & drop** — Drop URLs from browsers, selected text, `.txt`, `.webloc`, or `.url` files
- **Cookie authentication** — Access private/age-restricted content via browser cookies
- **Post-processing** — Embed thumbnails, metadata, subtitles, chapters; SponsorBlock integration
- **Library management** — Browse, search, filter, and organize downloaded media
- **YouTube channel folders** — Automatically organizes downloads into channel-name subfolders
- **Channel monitoring** — Watch YouTube channels and automatically check for new uploads on schedule or app startup
- **Download notifications** — Show a desktop notification when downloads finish
- **URL history** — Recent URLs are saved automatically and accessible via the clock icon
- **Auto yt-dlp install** — If yt-dlp is not found, install it directly from the app

### 🔒 Streaming Sites & Protected Content <sup>advanced</sup>

> **Download from sites that stream via HLS (`.m3u8`) or sit behind anti-bot protection.**

- **Auto-detect embedded media** — Paste the **page URL** and YTDown scans the page for embedded HLS/`.m3u8`/video URLs automatically (toggle in Advanced settings).
- **Manual stream URL** — When a site serves a direct `.m3u8` that yt-dlp can't analyze, paste it into the collapsible **Manual stream URL** panel in the download dialog. Pasting a direct media URL opens and fills this panel for you.
- **Referer** — Many CDNs require the source page as the `Referer`. Using the browser-capture button on a video page pre-fills the Referer field automatically.
- **Cloudflare auto-retry** — When a download fails with a Cloudflare anti-bot 403, YTDown retries once automatically with `--extractor-args generic:impersonate`.
- **PNG-disguised HLS recovery** — Some players disguise video segments as PNG images, which normally yields an unplayable file. YTDown detects this after download and automatically rebuilds a playable MP4.
- **Manual title** — For sites where no title can be fetched, type one in the dialog (it becomes the filename). The browser-capture button also fills this from the page title automatically.

> [!NOTE]
> **A red "failed to fetch info" error can be normal.** Protected sites (e.g. Cloudflare-guarded pages) often block the metadata request. You can still download: paste the direct `.m3u8` into the **Manual stream URL** panel, set the **Referer** to the source page, and start. The error only means the *preview* couldn't load — not that the download will fail.

> [!IMPORTANT]
> **Known limitations for these sites:** thumbnails may be unavailable (the page's image can't be fetched through the protection), and resuming an interrupted stream download does not currently re-apply the Referer.

### 🖼 Image Download

> **Scrape and download images from any web page.**

- **Page scraping** — Enter a URL to scan for images with size filtering (min width/height)
- **Browser URL capture** — Grab the current page URL from your browser directly in the image download view
- **Preview & select** — Browse scraped images in a thumbnail grid, select which ones to download
- **WebP conversion** — Optionally convert images to WebP format on download
- **Gallery view** — Browse downloaded images organized by session with adjustable thumbnail sizes
- **Slideshow** — Fullscreen slideshow with keyboard navigation, auto-play, and speed controls

### General

- **Custom background** — Set separate wallpapers for light and dark mode
- **Multilingual UI** — Interface available in 8 languages: Japanese, English, German, Spanish, French, Korean, Portuguese (Brazil), Traditional Chinese

### Platform Support

| Feature | macOS | Windows | Linux |
|---------|:-----:|:-------:|:-----:|
| Video/audio download | ✅ | ✅ | ✅ |
| Image scraping & download | ✅ | ✅ | ✅ |
| Browser URL capture | ✅ | — | — |
| Pause / Resume download | ✅ | — | ✅ |
| Move to Trash | ✅ | ✅ | ✅ |
| Reveal in file manager | ✅ | ✅ | ✅ |

> [!IMPORTANT]
> Current real-device testing has only been performed on macOS Intel. Windows, Linux, and macOS Apple Silicon (arm64) have not been validated on physical machines yet. The releases only include the macOS app; on Windows and Linux, you need to build it from source.

## Installation

### Requirements

- **yt-dlp** — If not installed, YTDown will offer to download and install it automatically. Or install manually:
  - macOS: `brew install yt-dlp`
  - Windows: `winget install yt-dlp` or `scoop install yt-dlp`
  - Linux: `sudo apt install yt-dlp` or download from [yt-dlp releases](https://github.com/yt-dlp/yt-dlp/releases)
  - Using yt-dlp from pyenv / pipx / pip instead of Homebrew? Enter its full path in **Settings → Advanced → yt-dlp path** (`~/` is expanded). Leave `auto` for auto-detection.
- **ffmpeg** — Required to merge separate video and audio files. macOS: `brew install ffmpeg`

### Download

1. Download the `.dmg` file from the [latest release](https://github.com/annrie/YTDown/releases/latest) (Intel and Apple Silicon).
2. Open it and drag YTDown into your Applications folder.
3. Follow "First launch" below to open it.

The releases only include the macOS app. On Windows and Linux, see [Build from Source](#build-from-source).

### First launch

YTDown is not notarized by Apple, so macOS blocks it the first time you open it. Close the warning, then follow the steps below. After that, it opens normally.

- **macOS 15 or later:** Open System Settings > Privacy & Security, scroll down to Security, and click "Open Anyway". Click "Open Anyway" again in the confirmation window, then enter your login password. The button in System Settings is available for about an hour after you try to open the app.
- **macOS 14 or earlier:** Right-click the app and choose "Open".

## Build from Source

### Prerequisites

- [Node.js](https://nodejs.org/) 22.12+
- [pnpm](https://pnpm.io/)
- [Rust](https://rustup.rs/) toolchain
- [Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/)

### Steps

```bash
git clone https://github.com/annrie/YTDown.git
cd YTDown
pnpm install

# Development
pnpm tauri dev

# Production build
pnpm tauri build
```

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Backend | Rust, Tauri v2, SQLite (rusqlite) |
| Frontend | Vue 3 (Composition API), TypeScript, Pinia |
| Styling | Tailwind CSS v4 |
| Internationalization | vue-i18n v11 (8 locales) |
| Video engine | yt-dlp |
| Image processing | Rust image crate (scraping, WebP conversion) |

## License

MIT

---

<a id="日本語"></a>

<p align="center">
  <img src="src-tauri/icons/icon.png" width="128" alt="YTDown アイコン" />
</p>

<h2 align="center">YTDown — 日本語ドキュメント</h2>

<p align="center">
  動画・音声・画像をウェブからダウンロードするネイティブデスクトップアプリ<br/>
  <strong>Tauri v2</strong> + <strong>Vue 3</strong> + <strong>yt-dlp</strong> で構築
</p>

---

### 主な機能

#### 🌐 ブラウザから URL をワンクリック取得 <sup>macOS 限定</sup>

> **コピー＆ペースト不要。ブラウザの URL をそのまま取得します。**

URL 入力欄の横にある **地球アイコン**（ <img src="https://api.iconify.design/mdi/web.svg?color=%23007aff" width="18" align="center" /> ）をクリックすると、最前面のブラウザタブから URL を自動的に取得してセットします。

**対応ブラウザ:** Safari, Chrome, Brave, Arc, Edge, Vivaldi, Opera, Firefox, Biscuit

> [!NOTE]
> この機能は macOS 固有の API（AppleScript / CoreGraphics）を使用しているため、**macOS でのみ利用可能**です。Windows・Linux では URL を手動で入力するか、クリップボードから貼り付けてください。

#### 動画・音声

- **マルチサイト対応** — YouTube, Vimeo, Twitter/X ほか yt-dlp が対応する [1000 以上のサイト](https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md)
- **映像 & 音声** — MP4, MKV, WebM, MP3, FLAC, M4A, WAV など多数のフォーマットに対応
- **画質選択** — 最高画質, 4K, 1080p, 720p, 480p から選択
- **プレイリスト対応** — プレイリスト全体を並列ダウンロード
- **一括ダウンロード** — 複数の URL をまとめて入力可能
- **URL ドラッグ&ドロップ** — ブラウザ、テキスト選択、`.txt`、`.webloc`、`.url` から URL をドロップ可能
- **Cookie 認証** — ブラウザの Cookie を利用して限定公開・年齢制限コンテンツにアクセス
- **ポストプロセス** — サムネイル・メタデータ・字幕・チャプターの埋め込み、SponsorBlock 対応
- **ライブラリ管理** — ダウンロード済みメディアの一覧・検索・フィルタリング
- **YouTube チャンネルフォルダ** — チャンネル名のサブフォルダに自動整理
- **チャンネル監視** — YouTube チャンネルを登録し、定期実行や起動時チェックで新着を自動確認
- **完了通知** — ダウンロード完了時にデスクトップ通知を表示
- **URL 履歴** — 直近の URL を自動保存、時計アイコンからすぐに呼び出し可能
- **yt-dlp 自動インストール** — yt-dlp 未検出時、アプリ内からワンクリックでインストール

#### 🔒 ストリーミングサイト・保護されたコンテンツ <sup>上級</sup>

> **HLS（`.m3u8`）配信やアンチボット保護のあるサイトからダウンロードします。**

- **埋め込みメディアの自動検出** — **ページの URL** を貼り付けると、ページ内の HLS/`.m3u8`/動画 URL を自動で探します（詳細設定でオン/オフ切替）。
- **手動ストリーム URL** — yt-dlp が解析できない直接 `.m3u8` は、ダウンロードダイアログの折りたたみ **手動ストリーム URL** 欄に貼り付けます。直接メディア URL を貼ると自動でこの欄が開いて入力されます。
- **Referer** — 多くの CDN は元ページを `Referer` として要求します。動画ページで「ブラウザから取得」ボタンを使うと Referer 欄が自動で埋まります。
- **Cloudflare 自動リトライ** — Cloudflare のアンチボット 403 で失敗した場合、`--extractor-args generic:impersonate` を付けて自動的に一度だけ再試行します。
- **PNG 偽装 HLS の自動復元** — 一部のプレイヤーは動画セグメントを PNG 画像に偽装しており、通常は再生できないファイルになります。YTDown はダウンロード後にこれを検出し、再生可能な MP4 へ自動で再構築します。
- **手動タイトル** — タイトルを取得できないサイト向けに、ダイアログでタイトルを入力できます（ファイル名になります）。「ブラウザから取得」ボタンはページタイトルからこれを自動入力します。

> [!NOTE]
> **赤い「情報取得に失敗」エラーは正常なことがあります。** 保護されたサイト（Cloudflare 配下のページ等）はメタデータ取得をブロックすることがよくあります。それでもダウンロードは可能です。直接 `.m3u8` を **手動ストリーム URL** 欄に貼り、**Referer** に元ページを設定して開始してください。このエラーは *プレビュー* が読めなかっただけで、ダウンロードが失敗するという意味ではありません。

> [!IMPORTANT]
> **これらのサイトの既知の制限:** サムネイルは取得できないことがあります（保護を越えてページの画像を取得できないため）。また、中断したストリームダウンロードの再開時に Referer が再適用されません。

#### 🖼 画像ダウンロード

> **ウェブページから画像をスクレイピングしてダウンロード**

- **ページスクレイピング** — URL を入力してページ内の画像を取得（最小幅・最小高さでフィルタリング可能）
- **ブラウザ URL 取得** — 画像ダウンロード画面からもブラウザの URL をワンクリックで取得可能
- **プレビュー & 選択** — サムネイルグリッドで画像を確認し、ダウンロードする画像を選択
- **WebP 変換** — ダウンロード時に WebP 形式への変換が可能
- **ギャラリー表示** — セッション別にダウンロード済み画像を一覧表示（サムネイルサイズ調整可能）
- **スライドショー** — フルスクリーン表示、キーボード操作、自動再生（速度調整付き）

#### 全般

- **背景画像のカスタマイズ** — ライトモード・ダークモードそれぞれに壁紙を設定可能
- **多言語対応** — 日本語・英語・ドイツ語・スペイン語・フランス語・韓国語・ポルトガル語（ブラジル）・繁体字中国語の 8 言語に対応

### プラットフォーム対応状況

| 機能 | macOS | Windows | Linux |
|------|:-----:|:-------:|:-----:|
| 動画・音声ダウンロード | ✅ | ✅ | ✅ |
| 画像スクレイピング & ダウンロード | ✅ | ✅ | ✅ |
| ブラウザ URL 取得 | ✅ | — | — |
| 一時停止 / 再開 | ✅ | — | ✅ |
| ゴミ箱へ移動 | ✅ | ✅ | ✅ |
| ファイルマネージャで表示 | ✅ | ✅ | ✅ |

> [!IMPORTANT]
> 現時点で実機確認を行っているのは macOS Intel 版のみです。Windows、Linux、macOS Apple Silicon（arm64）では、まだ実機での検証をしていません。配布しているのは macOS 版だけで、Windows と Linux ではソースからのビルドが必要です。

### インストール

#### 必要なもの

- **yt-dlp** — 未インストールの場合、アプリ内から自動でダウンロード・インストールできます。手動の場合:
  - macOS: `brew install yt-dlp`
  - Windows: `winget install yt-dlp` または `scoop install yt-dlp`
  - Linux: `sudo apt install yt-dlp` または [yt-dlp リリースページ](https://github.com/yt-dlp/yt-dlp/releases)からダウンロード
  - Homebrew 以外（pyenv / pipx / pip）の yt-dlp を使う場合は、**設定 → 詳細設定 → yt-dlp パス** にフルパスを入力してください（`~/` 展開可）。`auto` のままなら自動検出です。
- **ffmpeg** — 別々に届く映像と音声を 1 つにまとめるために必要です。macOS: `brew install ffmpeg`

#### ダウンロード

1. [最新版のページ](https://github.com/annrie/YTDown/releases/latest)から、`.dmg` のファイルをダウンロードします（Intel / Apple Silicon 共通）。
2. 開いて、YTDown を「アプリケーション」フォルダに入れます。
3. 下の「初回の起動」のとおりに開きます。

配布しているのは macOS 版だけです。Windows と Linux では、[ソースからビルド](#ソースからビルド)してください。

#### 初回の起動

YTDown は Apple の公証を受けていないため、最初に開くと macOS に止められます。警告を閉じてから、次のとおりに開いてください。2 回目からは普通に開けます。

- **macOS 15 以降:** 「システム設定」→「プライバシーとセキュリティ」を開き、下のほうの「セキュリティ」で「このまま開く」を押します。確認の画面でもう一度「このまま開く」を押し、ログインパスワードを入力します。設定にボタンが出るのは、アプリを開こうとしてから約 1 時間です。
- **macOS 14 以前:** アプリを右クリックして「開く」を選びます。

### ソースからビルド

```bash
git clone https://github.com/annrie/YTDown.git
cd YTDown
pnpm install
pnpm tauri dev      # 開発モード
pnpm tauri build    # プロダクションビルド
```

---

## Responsible Use / 責任ある利用のお願い

> [!IMPORTANT]
> YTDown is a general-purpose downloader intended for content you have the right to save — your own uploads, works you are licensed to download, public-domain or Creative Commons media, and offline viewing where it is permitted. **Please respect copyright and each site's Terms of Service, and use YTDown only for content you are entitled to download.** You are responsible for how you use this tool.
>
> YTDown は、あなたが保存する権利を持つコンテンツのためのダウンローダーです（自分がアップロードした動画、ダウンロードが許諾された作品、パブリックドメインや Creative Commons のメディア、許可されたオフライン視聴など）。**著作権および各サイトの利用規約を尊重し、ダウンロードする権利を持つコンテンツにのみご利用ください。** 本ツールの使い方についての責任は利用者にあります。

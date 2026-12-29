# Changelog


## v0.6.14

[compare changes](https://github.com/annrie/YTDown/compare/v0.6.13...v0.6.14)

### 🐛 バグ修正

- **download:** 🐛 保存した動画の場所を正しく記録する / Record where the video was actually saved ([a2de4e8](https://github.com/annrie/YTDown/commit/a2de4e8))

### 📖 ドキュメント

- **readme:** 📖 入れ方と初回の起動の案内を直す / Fix installation and first-launch instructions ([e598702](https://github.com/annrie/YTDown/commit/e598702))
- **readme:** 📖 必要なものに ffmpeg を追加 / Add ffmpeg to the requirements ([3c5c3e2](https://github.com/annrie/YTDown/commit/3c5c3e2))
- **readme:** 📸 先頭の画像をダウンロードの画面に差し替え / Replace the main screenshot with the download dialog ([028320f](https://github.com/annrie/YTDown/commit/028320f))
- **download:** Write the new code comments in English ([6695bd0](https://github.com/annrie/YTDown/commit/6695bd0))

### 📦 ビルド

- **deps:** Bump semver to 7.8.6 to clear a ReDoS advisory ([6185e74](https://github.com/annrie/YTDown/commit/6185e74))

### ❤️ Contributors

- Annrie ([@annrie](https://github.com/annrie))
- Claude <noreply@anthropic.com>

## v0.6.13

[compare changes](https://github.com/annrie/YTDown/compare/v0.6.12...v0.6.13)

### 🐛 バグ修正

- **deps:** Bump cookie to 0.18.4 (GHSA-8wcq-xq25-7fhm) ([5e513c1](https://github.com/annrie/YTDown/commit/5e513c1))
- **library:** Add "remove from list" and stop importing unrelated files ([c2bb2ef](https://github.com/annrie/YTDown/commit/c2bb2ef))
- **library:** Grant the remove_from_library command permission ([181d1e7](https://github.com/annrie/YTDown/commit/181d1e7))
- **library:** Show all selection actions at once and confirm permanent delete ([02142cd](https://github.com/annrie/YTDown/commit/02142cd))

### ❤️ Contributors

- Annrie ([@annrie](https://github.com/annrie))

## v0.6.12

[compare changes](https://github.com/annrie/YTDown/compare/v0.6.11...v0.6.12)

### 🐛 バグ修正

- Hint pip users to upgrade yt-dlp with [default] extras ([e27d51e](https://github.com/annrie/YTDown/commit/e27d51e))
- **deps:** Override glob/minimatch and bump ws for security advisories ([5e87c42](https://github.com/annrie/YTDown/commit/5e87c42))

### 🎨 コードスタイル

- Apply cargo fmt to the Rust sources ([b28b9ee](https://github.com/annrie/YTDown/commit/b28b9ee))

### ❤️ Contributors

- Annrie ([@annrie](https://github.com/annrie))

## v0.6.11

[compare changes](https://github.com/annrie/YTDown/compare/v0.6.10...v0.6.11)

## v0.6.10

[compare changes](https://github.com/annrie/YTDown/compare/v0.6.9...v0.6.10)

### 🐛 バグ修正

- **ytdlp:** 🐛 JSランタイムを自動検出して --js-runtimes を渡す / Auto-detect a JS runtime and pass --js-runtimes to yt-dlp ([75b77b9](https://github.com/annrie/YTDown/commit/75b77b9))
- **ytdlp:** 🐛 JSランタイムの最低版と yt-dlp の対応を確かめてから渡す / Verify runtime versions and yt-dlp support before passing --js-runtimes ([37fecff](https://github.com/annrie/YTDown/commit/37fecff))

### 📦 ビルド

- **deps:** ⬆️ happy-dom 21.0.4 で pnpm audit の High 2件を解消 / Bump happy-dom to 21.0.4 to fix 2 High pnpm audit findings ([8566377](https://github.com/annrie/YTDown/commit/8566377))

### ❤️ Contributors

- Annrie ([@annrie](https://github.com/annrie))

## v0.6.9

[compare changes](https://github.com/annrie/YTDown/compare/v0.6.8...v0.6.9)

### 📖 ドキュメント

- 📸 READMEに設定画面のスクリーンショットを追加 / Add settings screen screenshot to README ([ce270ab](https://github.com/annrie/YTDown/commit/ce270ab))

### 📦 ビルド

- **deps:** ⬆️ tauri 2.12.5(セキュリティ修正)・vite 8.3.5・vue 3.5.44 ほか minor/patch 一括更新 / Bump tauri to 2.12.5 (security fix), vite, vue and other minor/patch deps ([f5584e4](https://github.com/annrie/YTDown/commit/f5584e4))

### ❤️ Contributors

- Annrie ([@annrie](https://github.com/annrie))

## v0.6.8

[compare changes](https://github.com/annrie/YTDown/compare/v0.6.7...v0.6.8)

### 📦 ビルド

- **macos:** 🔧 リリースバンドルをアドホック署名する / Ad-hoc sign macOS bundles at build time ([#5](https://github.com/annrie/YTDown/pull/5))
- 🔧 リリーススクリプトで版数を一括同期 / Add release script that syncs every version field ([#6](https://github.com/annrie/YTDown/pull/6))
- **deps:** ⬆️ tauri 2.11.6(セキュリティ修正)・vite 8.3.1・vue 3.5.43 ほか minor/patch 一括更新 / Bump tauri to 2.11.6 (security fix), vite, vue and other minor/patch deps ([de23000](https://github.com/annrie/YTDown/commit/de23000))

### 🧹 ビルドプロセスまたは補助ツールの変更

- 🔧 Codex 用の設定・指示書・スキルを追跡 / Track Codex settings, AGENTS.md and agent skills ([d72ebb3](https://github.com/annrie/YTDown/commit/d72ebb3))

### ❤️ Contributors

- Annrie ([@annrie](https://github.com/annrie))

## v0.6.7

[compare changes](https://github.com/annrie/YTDown/compare/v0.6.6...v0.6.7)

### 🐛 バグ修正

- 🐛 設定の yt-dlp パスが検出に使われない問題を修正 / Wire the manual yt-dlp path setting into detection ([#3](https://github.com/annrie/YTDown/pull/3))
- 🐛 チャンネル監視追加ダイアログが開かない問題を修正 / Escape @ in the channel URL placeholder so the dialog renders ([#4](https://github.com/annrie/YTDown/pull/4))

### ❤️ Contributors

- Annrie ([@annrie](https://github.com/annrie))

## v0.6.6

[compare changes](https://github.com/annrie/YTDown/compare/v0.6.5...v0.6.6)

### 📖 ドキュメント

- 📛 READMEにリリースバージョンバッジを追加 ([49d59c5](https://github.com/annrie/YTDown/commit/49d59c5))
- 📄 READMEに責任ある利用のお願い(英日)を追記 ([117ef12](https://github.com/annrie/YTDown/commit/117ef12))

### 📦 ビルド

- **deps:** ⬆️ Snyk指摘のnanoid/postcssを更新しminor/patch一括適用 ([42434f0](https://github.com/annrie/YTDown/commit/42434f0))
- **deps:** ⬆️ vue-i18n 11へメジャー移行しTuneRと系列を統一 ([9498a51](https://github.com/annrie/YTDown/commit/9498a51))
- **deps:** ⬆️ pinia 4へメジャー移行し必須peerの@vue/devtools-apiを追加 ([#2](https://github.com/annrie/YTDown/pull/2))

### 🧹 ビルドプロセスまたは補助ツールの変更

- 🔖 Cargo.tomlのバージョンを0.6.5へ同期 ([9108d15](https://github.com/annrie/YTDown/commit/9108d15))

### 🤖 CI関連

- 👷 pnpmと実在するbuild scriptに合わせたValidateワークフローを追加 ([ad4a442](https://github.com/annrie/YTDown/commit/ad4a442))

### ❤️ Contributors

- Annrie ([@annrie](https://github.com/annrie))

## v0.6.5

[compare changes](https://github.com/annrie/YTDown/compare/v0.6.4...v0.6.5)

### 🚀 新機能

- **download:** 🎬 保護サイト・HLSストリーミング対応を追加 ([a0b019e](https://github.com/annrie/YTDown/commit/a0b019e))

### ❤️ Contributors

- Annrie ([@annrie](https://github.com/annrie))

## v0.6.4

[compare changes](https://github.com/annrie/YTDown/compare/v0.6.3...v0.6.4)

### 📦 ビルド

- **deps:** ⬆️ tauri 2.11.5ほかminor/patch一括更新 ([eb82cff](https://github.com/annrie/YTDown/commit/eb82cff))
- **release:** 🔧 changelogenによるリリースフローを導入 ([a872b55](https://github.com/annrie/YTDown/commit/a872b55))

### 🧹 ビルドプロセスまたは補助ツールの変更

- Add MIT license ([9059d4b](https://github.com/annrie/YTDown/commit/9059d4b))
- Update Cargo.lock ([70651f2](https://github.com/annrie/YTDown/commit/70651f2))

### ❤️ Contributors

- Annrie ([@annrie](https://github.com/annrie))


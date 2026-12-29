use std::process::Stdio;
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use super::parser::{parse_progress_line, parse_video_info, VideoInfo};

#[derive(Clone)]
pub struct DownloadConfig {
    pub ytdlp_path: String,
    pub url: String,
    pub format: String,
    pub quality: String,
    pub output_dir: String,
    pub output_template: String,
    pub embed_thumbnail: bool,
    pub embed_metadata: bool,
    pub write_subs: bool,
    pub embed_subs: bool,
    pub embed_chapters: bool,
    pub sponsorblock: bool,
    pub custom_format: Option<String>,
    pub cookie_browser: Option<String>,
    pub cookie_file: Option<String>,
    /// "single" = first item only, "all" = entire playlist (unused, kept for compatibility)
    #[allow(dead_code)]
    pub playlist_mode: String,
    // Advanced options
    pub restrict_filenames: bool,
    pub no_overwrites: bool,
    pub geo_bypass: bool,
    pub rate_limit: Option<String>,
    pub sub_lang: Option<String>,
    pub convert_subs: Option<String>,
    pub recode_video: Option<String>,
    pub retries: u32,
    pub proxy: Option<String>,
    pub referer: Option<String>,
    pub user_agent: Option<String>,
    pub generic_impersonate: bool,
    /// 手動指定タイトル。Someの場合yt-dlp由来のタイトルでDBを上書きしない
    pub custom_title: Option<String>,
    pub extra_args: Vec<String>,
}

/// GUI apps on macOS do not inherit the user's shell PATH.
/// Ensure yt-dlp can find helper binaries such as ffmpeg and JS runtimes.
pub fn augmented_path_env() -> String {
    let current = std::env::var("PATH").unwrap_or_default();
    let extra = ["/usr/local/bin", "/opt/homebrew/bin", "/usr/bin"];
    let mut parts: Vec<&str> = current.split(':').filter(|part| !part.is_empty()).collect();
    for path in &extra {
        if !parts.contains(path) {
            parts.push(path);
        }
    }
    parts.join(":")
}

/// Fetch video info (formats, metadata) without downloading
pub async fn fetch_info(
    ytdlp_path: &str,
    url: &str,
    cookie_browser: Option<&str>,
    cookie_file: Option<&str>,
    referer: Option<&str>,
    user_agent: Option<&str>,
    generic_impersonate: bool,
) -> Result<VideoInfo, String> {
    let mut args = vec![
        "--dump-json".to_string(),
        "--no-download".to_string(),
        "--no-playlist".to_string(),
    ];
    if let Some(browser) = cookie_browser {
        args.extend(["--cookies-from-browser".to_string(), browser.to_string()]);
    }
    if let Some(file) = cookie_file {
        args.extend(["--cookies".to_string(), file.to_string()]);
    }
    if let Some(value) = referer.filter(|value| !value.trim().is_empty()) {
        args.extend(["--referer".to_string(), value.to_string()]);
    }
    if let Some(value) = user_agent.filter(|value| !value.trim().is_empty()) {
        args.extend(["--user-agent".to_string(), value.to_string()]);
    }
    if generic_impersonate {
        append_generic_impersonate_args(&mut args);
    }
    args.push(url.to_string());
    super::js_runtime::prepend_js_runtime_args(ytdlp_path, &mut args).await;

    let result = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        Command::new(ytdlp_path)
            .args(&args)
            .env("PATH", augmented_path_env())
            .output(),
    )
    .await
    .map_err(|_| "yt-dlp の情報取得がタイムアウトしました（30秒）".to_string())?
    .map_err(|e| format!("Failed to execute yt-dlp: {}", e))?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!("yt-dlp error: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&result.stdout);
    parse_video_info(&stdout)
}

/// Playlist item info returned by fetch_playlist_items
#[derive(Debug, Clone, serde::Serialize)]
pub struct PlaylistItemInfo {
    pub url: String,
    pub title: Option<String>,
    pub channel: Option<String>,
    pub channel_id: Option<String>,
    pub channel_url: Option<String>,
    pub site: Option<String>,
    pub thumbnail_url: Option<String>,
    pub duration: Option<i64>,
}

/// Fetch all items in a playlist using --flat-playlist --dump-json
/// Falls back to --dump-json --yes-playlist if --flat-playlist fails
pub async fn fetch_playlist_items(
    ytdlp_path: &str,
    url: &str,
    cookie_browser: Option<&str>,
    cookie_file: Option<&str>,
) -> Result<Vec<PlaylistItemInfo>, String> {
    // Build cookie args
    let mut cookie_args: Vec<String> = Vec::new();
    if let Some(browser) = cookie_browser {
        cookie_args.extend(["--cookies-from-browser".to_string(), browser.to_string()]);
    }
    if let Some(file) = cookie_file {
        cookie_args.extend(["--cookies".to_string(), file.to_string()]);
    }

    // Strategy 1: --flat-playlist --dump-json (fast, metadata only)
    let items = try_fetch_playlist(ytdlp_path, url, &cookie_args, true).await;
    if let Ok(ref list) = items {
        if !list.is_empty() {
            return items;
        }
    }

    // Strategy 2: --dump-json --yes-playlist (slower, full info per item)
    let items = try_fetch_playlist(ytdlp_path, url, &cookie_args, false).await;
    if let Ok(ref list) = items {
        if !list.is_empty() {
            return items;
        }
    }

    items
}

async fn try_fetch_playlist(
    ytdlp_path: &str,
    url: &str,
    cookie_args: &[String],
    flat: bool,
) -> Result<Vec<PlaylistItemInfo>, String> {
    let mut args: Vec<String> = if flat {
        vec![
            "--flat-playlist".to_string(),
            "--dump-json".to_string(),
            "--yes-playlist".to_string(),
        ]
    } else {
        vec![
            "--dump-json".to_string(),
            "--yes-playlist".to_string(),
            "--no-download".to_string(),
        ]
    };
    args.extend(cookie_args.iter().cloned());
    args.push(url.to_string());
    if !flat {
        // 動画ごとの完全な情報取得は、YouTube の JS チャレンジを解く必要がある
        super::js_runtime::prepend_js_runtime_args(ytdlp_path, &mut args).await;
    }

    let timeout_secs = if flat { 60 } else { 120 };
    let result = tokio::time::timeout(
        std::time::Duration::from_secs(timeout_secs),
        Command::new(ytdlp_path)
            .args(&args)
            .env("PATH", augmented_path_env())
            .output(),
    )
    .await
    .map_err(|_| "プレイリスト情報の取得がタイムアウトしました".to_string())?
    .map_err(|e| format!("Failed to execute yt-dlp: {}", e))?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!("yt-dlp error: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&result.stdout);
    Ok(parse_playlist_json(&stdout))
}

fn parse_playlist_json(stdout: &str) -> Vec<PlaylistItemInfo> {
    let mut items = Vec::new();
    for line in stdout.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
            let video_url = v["url"]
                .as_str()
                .or_else(|| v["webpage_url"].as_str())
                .map(|s| s.to_string());
            if let Some(url) = video_url {
                items.push(PlaylistItemInfo {
                    url,
                    title: v["title"].as_str().map(|s| s.to_string()),
                    channel: v["channel"]
                        .as_str()
                        .or(v["uploader"].as_str())
                        .map(|s| s.to_string()),
                    channel_id: v["channel_id"].as_str().map(|s| s.to_string()),
                    channel_url: v["channel_url"].as_str().map(|s| s.to_string()),
                    site: v["ie_key"]
                        .as_str()
                        .or(v["extractor_key"].as_str())
                        .map(|s| s.to_string()),
                    thumbnail_url: v["thumbnail"]
                        .as_str()
                        .or(v["thumbnails"]
                            .as_array()
                            .and_then(|a| a.last())
                            .and_then(|t| t["url"].as_str()))
                        .map(|s| s.to_string()),
                    duration: v["duration"].as_f64().map(|d| d as i64),
                });
            }
        }
    }
    items
}

/// Marks the saved path in the output of `--print after_move`
const PATH_PREFIX: &str = "YTDOWN_PATH:";

/// Arguments shared by every download
fn base_download_args() -> Vec<String> {
    vec![
        "--newline".to_string(),
        "--progress".to_string(),
        "--no-playlist".to_string(),
        // Keep the download time even if the user's yt-dlp config sets --mtime. On macOS that
        // also rewinds the creation time, which breaks the import check in library.rs
        "--no-mtime".to_string(),
        "--print".to_string(),
        "before_dl:YTDOWN_TITLE:%(title)s".to_string(),
        // --print implies --quiet, so "Destination:" and "[Merger]" lines never appear.
        // Ask for the final path after merging, converting and moving. It is also printed
        // when the download is skipped because the file already exists
        "--print".to_string(),
        format!("after_move:{PATH_PREFIX}%(filepath)s"),
    ]
}

/// Start a download, emitting progress events
/// async再帰（モニタタスク内からのCloudflare再試行）のための型消去ヘルパ
fn start_download_boxed(
    app: AppHandle,
    download_id: i64,
    config: DownloadConfig,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<u32, String>> + Send + 'static>> {
    Box::pin(start_download(app, download_id, config))
}

pub async fn start_download(
    app: AppHandle,
    download_id: i64,
    config: DownloadConfig,
) -> Result<u32, String> {
    // Cloudflare検知時の自動再試行用（モニタタスクへ渡す）
    let retry_config = config.clone();
    let mut args = base_download_args();

    // Format selection
    if let Some(ref custom) = config.custom_format {
        args.extend(["-f".to_string(), custom.clone()]);
    } else {
        let format_str = build_format_string(&config.format, &config.quality);
        args.extend(["-f".to_string(), format_str]);

        match config.format.as_str() {
            "mp3" | "m4a" | "flac" | "wav" | "opus" => {
                args.push("-x".to_string());
                args.extend(["--audio-format".to_string(), config.format.clone()]);
            }
            _ => {}
        }
    }

    // Output
    let output_path = std::path::PathBuf::from(&config.output_dir)
        .join(&config.output_template)
        .to_string_lossy()
        .to_string();
    args.extend(["-o".to_string(), output_path]);

    // Post-process options
    if config.embed_thumbnail {
        args.push("--write-thumbnail".to_string());
        args.push("--convert-thumbnails".to_string());
        args.push("jpg".to_string());
        args.push("--embed-thumbnail".to_string());
    }
    if config.embed_metadata {
        args.push("--embed-metadata".to_string());
    }
    if config.write_subs || config.embed_subs {
        args.extend(["--write-subs".to_string(), "--write-auto-subs".to_string()]);
    }
    if config.embed_subs {
        args.push("--embed-subs".to_string());
    }
    if config.embed_chapters {
        args.push("--embed-chapters".to_string());
    }
    if config.sponsorblock {
        args.push("--sponsorblock-remove".to_string());
    }

    // Cookies
    if let Some(ref browser) = config.cookie_browser {
        if browser != "none" {
            args.extend(["--cookies-from-browser".to_string(), browser.clone()]);
        }
    }
    if let Some(ref cookie_file) = config.cookie_file {
        if !cookie_file.is_empty() {
            args.extend(["--cookies".to_string(), cookie_file.clone()]);
        }
    }

    // Advanced options
    if config.restrict_filenames {
        args.push("--restrict-filenames".to_string());
    }
    if config.no_overwrites {
        args.push("--no-overwrites".to_string());
    }
    if config.geo_bypass {
        args.push("--geo-bypass".to_string());
    }
    if let Some(ref limit) = config.rate_limit {
        args.extend(["-r".to_string(), limit.clone()]);
    }
    if let Some(ref lang) = config.sub_lang {
        args.extend(["--sub-lang".to_string(), lang.clone()]);
    }
    if let Some(ref fmt) = config.convert_subs {
        args.extend(["--convert-subs".to_string(), fmt.clone()]);
    }
    if let Some(ref fmt) = config.recode_video {
        args.extend(["--recode-video".to_string(), fmt.clone()]);
    }
    if config.retries != 10 {
        args.extend(["--retries".to_string(), config.retries.to_string()]);
    }
    if let Some(ref proxy) = config.proxy {
        args.extend(["--proxy".to_string(), proxy.clone()]);
    }
    if let Some(ref referer) = config.referer {
        args.extend(["--referer".to_string(), referer.clone()]);
    }
    if let Some(ref user_agent) = config.user_agent {
        args.extend(["--user-agent".to_string(), user_agent.clone()]);
    }
    if config.generic_impersonate {
        append_generic_impersonate_args(&mut args);
    }
    // Extra custom args
    args.extend(config.extra_args.iter().cloned());

    args.push(config.url);
    super::js_runtime::prepend_js_runtime_args(&config.ytdlp_path, &mut args).await;

    let mut child = Command::new(&config.ytdlp_path)
        .args(&args)
        .env("PATH", augmented_path_env())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn yt-dlp: {}", e))?;

    let pid = child.id().ok_or("Failed to get PID")?;

    // Stream stdout and stderr in parallel for progress
    let stdout = child.stdout.take().ok_or("Failed to capture stdout")?;
    let stderr = child.stderr.take().ok_or("Failed to capture stderr")?;
    let app_clone = app.clone();
    let download_url = args.last().cloned().unwrap_or_default(); // URL is the last arg

    // Collect stderr file paths and error messages in shared containers
    let stderr_file_path = std::sync::Arc::new(tokio::sync::Mutex::new(None::<String>));
    let stderr_path_clone = stderr_file_path.clone();
    let stderr_errors = std::sync::Arc::new(tokio::sync::Mutex::new(Vec::<String>::new()));
    let stderr_errors_clone = stderr_errors.clone();

    // Read stderr concurrently
    let stderr_task = tokio::spawn(async move {
        let reader = BufReader::new(stderr);
        let mut lines = reader.lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(path) = extract_file_path(&line) {
                *stderr_path_clone.lock().await = Some(path);
            }
            // Collect ERROR lines for user-visible error messages
            if line.starts_with("ERROR:") || line.contains("ERROR:") {
                stderr_errors_clone.lock().await.push(line);
            }
        }
    });

    tokio::spawn(async move {
        let reader = BufReader::new(stdout);
        let mut lines = reader.lines();
        let mut final_file_path: Option<String> = None;
        // 手動タイトル指定時は、それを初期値にしてyt-dlp由来の上書きを抑止する
        let keep_title = retry_config.custom_title.is_some();
        let mut current_title: Option<String> = retry_config.custom_title.clone();
        let mut title_saved = keep_title;

        while let Ok(Some(line)) = lines.next_line().await {
            // Extract title from --print "before_dl:YTDOWN_TITLE:%(title)s"
            if let Some(title) = line.strip_prefix("YTDOWN_TITLE:") {
                let title = title.trim();
                if !keep_title && !title.is_empty() && title != "NA" {
                    current_title = Some(title.to_string());
                    // Save title to DB immediately (once)
                    if !title_saved {
                        if let Some(state) = app_clone.try_state::<crate::state::AppState>() {
                            if let Ok(db) = state.db.try_lock() {
                                let _ = crate::db::queries::update_download_title(
                                    &db,
                                    download_id,
                                    title,
                                );
                            }
                        }
                        title_saved = true;
                    }
                    // Emit title update event immediately
                    let event = serde_json::json!({
                        "download_id": download_id,
                        "percent": 0.0,
                        "speed_bps": 0,
                        "speed_str": "",
                        "eta_secs": 0,
                        "eta_str": "",
                        "downloaded_bytes": 0,
                        "total_bytes": null,
                        "status": "downloading",
                        "title": title,
                    });
                    let _ = app_clone.emit("download-progress", event);
                }
            }

            // Saved path from --print after_move (Destination/Merger lines only appear
            // when the user's extra args turn quiet mode off)
            if let Some(path) = parse_printed_path(&line).or_else(|| extract_file_path(&line)) {
                if current_title.is_none() {
                    if let Some(filename) = std::path::Path::new(&path).file_stem() {
                        current_title = Some(filename.to_string_lossy().to_string());
                    }
                }
                final_file_path = Some(path);
            }

            if let Some(progress) = parse_progress_line(&line) {
                let mut event = serde_json::json!({
                    "download_id": download_id,
                    "percent": progress.percent,
                    "speed_bps": progress.speed_bps,
                    "speed_str": progress.speed_str,
                    "eta_secs": progress.eta_secs,
                    "eta_str": progress.eta_str,
                    "downloaded_bytes": progress.downloaded_bytes,
                    "total_bytes": progress.total_bytes,
                    "status": "downloading",
                });
                if let Some(ref t) = current_title {
                    event["title"] = serde_json::json!(t);
                }
                let _ = app_clone.emit("download-progress", event);
            }
        }

        // Wait for stderr task to finish
        let _ = stderr_task.await;
        if final_file_path.is_none() {
            final_file_path = stderr_file_path.lock().await.clone();
        }

        // Wait for the child process to finish
        if let Ok(status) = child.wait().await {
            // Cloudflareアンチボットによる失敗は generic:impersonate 付きで一度だけ自動再試行
            if !status.success() && !retry_config.generic_impersonate {
                let raw_errors = stderr_errors.lock().await.join("\n");
                if is_cloudflare_impersonate_error(&raw_errors) {
                    eprintln!(
                        "[YTDown] Cloudflare 403 detected; retrying download {download_id} with generic:impersonate"
                    );
                    let mut retry = retry_config.clone();
                    retry.generic_impersonate = true;
                    match start_download_boxed(app_clone.clone(), download_id, retry).await {
                        Ok(new_pid) => {
                            // キャンセル/一時停止が新プロセスへ効くようpidを差し替える
                            if let Some(state) = app_clone.try_state::<crate::state::AppState>() {
                                let mut downloads = state.active_downloads.lock().await;
                                if let Some(dl) = downloads.get_mut(&download_id) {
                                    dl.pid = new_pid;
                                }
                            }
                            return;
                        }
                        Err(err) => {
                            eprintln!("[YTDown] impersonate retry failed to start: {err}");
                        }
                    }
                }
            }
            let final_status = if status.success() {
                "completed"
            } else {
                "error"
            };

            // Build error message from stderr if download failed
            let error_msg = if !status.success() {
                let errors = stderr_errors.lock().await;
                if errors.is_empty() {
                    None
                } else {
                    // Build a user-friendly error message
                    let raw = errors.join("\n");
                    Some(humanize_ytdlp_error(&raw))
                }
            } else {
                None
            };

            // Update DB status and file_path BEFORE emitting event
            if let Some(state) = app_clone.try_state::<crate::state::AppState>() {
                {
                    let db = state.db.lock().await;
                    if let Some(ref msg) = error_msg {
                        let _ = crate::db::queries::update_download_error(&db, download_id, msg);
                    } else {
                        let _ = crate::db::queries::update_download_status(
                            &db,
                            download_id,
                            final_status,
                        );
                    }

                    // No path means nothing was saved, e.g. the video did not match a filter.
                    // Guessing could record a file that belongs to a parallel download
                    if status.success() {
                        if let Some(ref path) = final_file_path {
                            recover_png_disguised_media(path);
                            let file_size = std::fs::metadata(path).ok().map(|m| m.len() as i64);
                            let _ = crate::db::queries::update_download_file_path(
                                &db,
                                download_id,
                                path,
                                file_size,
                            );
                            ensure_local_thumbnail(&db, download_id, path);
                        }
                    }

                    // Record completed download in history
                    if status.success() {
                        let hist_path = final_file_path.as_deref().or_else(|| {
                            // Try latest file if direct path not found
                            None
                        });
                        // Get site from downloads table
                        let site: Option<String> = db
                            .query_row(
                                "SELECT site FROM downloads WHERE id = ?1",
                                rusqlite::params![download_id],
                                |row| row.get(0),
                            )
                            .ok();
                        let _ = crate::db::queries::insert_history_entry(
                            &db,
                            &download_url,
                            current_title.as_deref(),
                            site.as_deref(),
                            hist_path,
                        );
                    }

                    // Force WAL checkpoint so readers see the update immediately
                    let _ = db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
                } // db lock released here
            }

            // Emit event AFTER DB is updated so frontend reads correct status
            let mut event = serde_json::json!({
                "download_id": download_id,
                "percent": if status.success() { 100.0 } else { 0.0 },
                "status": final_status,
            });
            if let Some(ref msg) = error_msg {
                event["error_message"] = serde_json::json!(msg);
            }
            let _ = app_clone.emit("download-progress", event);

            // Send native notification on success
            if status.success() {
                let body = current_title
                    .as_deref()
                    .unwrap_or("ダウンロードが完了しました");
                crate::notify(&app_clone, "YTDown", body);
            }
        }
    });

    Ok(pid)
}

fn append_generic_impersonate_args(args: &mut Vec<String>) {
    args.extend([
        "--extractor-args".to_string(),
        "generic:impersonate".to_string(),
    ]);
}

/// PNG偽装HLS由来の再生不能MP4を検出したら復元する。失敗はログのみ（原ファイルは温存）。
/// 通常ファイルは即座に素通りするので全ダウンロード完了後に呼んで良い。
fn recover_png_disguised_media(path: &str) {
    match crate::media_recovery::recover_if_png_disguised(std::path::Path::new(path)) {
        Ok(true) => eprintln!("[YTDown] recovered PNG-disguised media: {path}"),
        Ok(false) => {}
        Err(err) => eprintln!("[YTDown] PNG-disguise recovery failed for {path}: {err}"),
    }
}

/// サムネイル未取得（Cloudflare配下でog:imageが取れなかった等）なら、
/// 落とした動画からフレームを抜いて data URI サムネイルを保存する。
fn ensure_local_thumbnail(db: &rusqlite::Connection, download_id: i64, path: &str) {
    match crate::db::queries::get_download_thumbnail(db, download_id) {
        Ok(Some(_)) => {} // 既にサムネイルあり（YouTube等）
        Ok(None) => {
            if let Some(data_uri) = crate::media_thumbnail::generate_thumbnail_data_uri(path) {
                let _ = crate::db::queries::update_download_thumbnail(db, download_id, &data_uri);
            }
        }
        Err(err) => eprintln!("[YTDown] thumbnail check failed for {download_id}: {err}"),
    }
}

/// yt-dlpのCloudflareアンチボット失敗（generic:impersonateで解決可能なもの）を判定する
pub fn is_cloudflare_impersonate_error(err: &str) -> bool {
    let lower = err.to_ascii_lowercase();
    lower.contains("cloudflare")
        && (lower.contains("anti-bot") || lower.contains("403"))
        && lower.contains("generic:impersonate")
}

/// Extract file path from yt-dlp output lines like:
/// `[Merger] Merging formats into "/path/to/file.mkv"`
/// `[download] Destination: /path/to/file.mp4`
/// `[ExtractAudio] Destination: /path/to/file.mp3`
fn extract_file_path(line: &str) -> Option<String> {
    // [Merger] Merging formats into "path"
    if line.contains("[Merger]") || line.contains("[Muxer]") {
        if let Some(start) = line.find('"') {
            if let Some(end) = line.rfind('"') {
                if end > start {
                    return Some(line[start + 1..end].to_string());
                }
            }
        }
    }
    // [ExtractAudio] Destination: path
    if line.contains("[ExtractAudio]") && line.contains("Destination:") {
        if let Some(idx) = line.find("Destination:") {
            let path = line[idx + 12..].trim();
            if !path.is_empty() {
                return Some(path.to_string());
            }
        }
    }
    // [download] Destination: path (last resort, may be intermediate)
    if line.contains("[download]") && line.contains("Destination:") {
        if let Some(idx) = line.find("Destination:") {
            let path = line[idx + 12..].trim();
            if !path.is_empty() {
                return Some(path.to_string());
            }
        }
    }
    None
}

/// Read the saved path that yt-dlp prints at `after_move`
fn parse_printed_path(line: &str) -> Option<String> {
    let path = line
        .strip_prefix(PATH_PREFIX)?
        .trim_end_matches(['\r', '\n']);
    (!path.is_empty() && path != "NA").then(|| path.to_string())
}

/// Convert raw yt-dlp error output into a user-friendly Japanese message
fn humanize_ytdlp_error(raw: &str) -> String {
    let lower = raw.to_lowercase();

    // Safari cookie access errors (macOS Full Disk Access required)
    if lower.contains("safari")
        && (lower.contains("permission")
            || lower.contains("could not find")
            || lower.contains("library")
            || lower.contains("failed to")
            || lower.contains("access"))
    {
        return "Safari の Cookie にアクセスできません。\nシステム設定 → プライバシーとセキュリティ → フルディスクアクセス で YTDown を許可してください。".to_string();
    }

    // Generic cookie/browser access errors
    if lower.contains("cookies")
        && (lower.contains("permission") || lower.contains("failed") || lower.contains("could not"))
    {
        return "ブラウザの Cookie にアクセスできませんでした。ブラウザが閉じている場合は起動するか、別のブラウザを選択してください。".to_string();
    }

    // Login required
    if lower.contains("sign in") || lower.contains("login") || lower.contains("authentication") {
        return "ログインが必要なコンテンツです。認証設定でブラウザを指定してください。"
            .to_string();
    }

    // Video unavailable
    if lower.contains("video unavailable") || lower.contains("private video") {
        return "この動画は利用できません（非公開・削除済み・地域制限など）。".to_string();
    }

    // Age restricted
    if lower.contains("age") && lower.contains("restrict") {
        return "年齢制限コンテンツです。認証設定でログイン済みブラウザを指定してください。"
            .to_string();
    }

    // Fallback: show the raw error (trimmed)
    let trimmed: String = raw
        .lines()
        .filter(|l| l.contains("ERROR:"))
        .map(|l| l.trim_start_matches("ERROR:").trim())
        .collect::<Vec<_>>()
        .join("\n");
    if trimmed.is_empty() {
        raw.to_string()
    } else {
        trimmed
    }
}

fn build_format_string(format: &str, quality: &str) -> String {
    let height = match quality {
        "4k" | "2160" => "2160",
        "1080" => "1080",
        "720" => "720",
        "480" => "480",
        _ => "",
    };

    match format {
        "mp3" | "m4a" | "flac" | "wav" | "opus" => "bestaudio/best".to_string(),
        "mp4" => {
            if height.is_empty() {
                "bestvideo[ext=mp4]+bestaudio[ext=m4a]/best[ext=mp4]/best".to_string()
            } else {
                format!("bestvideo[ext=mp4][height<={}]+bestaudio[ext=m4a]/bestvideo[ext=mp4]+bestaudio[ext=m4a]/best[ext=mp4]/best", height)
            }
        }
        "webm" => {
            if height.is_empty() {
                "bestvideo[ext=webm]+bestaudio[ext=webm]/best[ext=webm]/best".to_string()
            } else {
                format!("bestvideo[ext=webm][height<={}]+bestaudio[ext=webm]/bestvideo[ext=webm]+bestaudio[ext=webm]/best[ext=webm]/best", height)
            }
        }
        _ => {
            if height.is_empty() {
                "bestvideo+bestaudio/best".to_string()
            } else {
                format!("bestvideo[height<={}]+bestaudio/best", height)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // `--print` implies --quiet, so "[download] Destination:" and "[Merger]" lines never appear.
    // Without after_move the saved path never reaches the app.
    #[test]
    fn asks_ytdlp_to_print_the_saved_path() {
        let args = base_download_args();
        assert!(args
            .windows(2)
            .any(|w| w[0] == "--print" && w[1] == "after_move:YTDOWN_PATH:%(filepath)s"));
    }

    #[test]
    fn reads_the_printed_path() {
        assert_eq!(
            parse_printed_path("YTDOWN_PATH:/Users/me/Movies/チャンネル 名/動画: その1.mp4"),
            Some("/Users/me/Movies/チャンネル 名/動画: その1.mp4".to_string())
        );
        assert_eq!(parse_printed_path("YTDOWN_PATH:NA"), None);
        assert_eq!(parse_printed_path("YTDOWN_PATH:"), None);
        assert_eq!(parse_printed_path("YTDOWN_TITLE:sample"), None);
    }
}

use crate::db::{models::Download, queries};
use crate::state::AppState;
use tauri::State;

fn expand_home_dir(path: &str) -> std::path::PathBuf {
    if let Some(stripped) = path.strip_prefix("~/") {
        return dirs::home_dir().unwrap_or_default().join(stripped);
    }
    std::path::PathBuf::from(path)
}

fn output_dir_from_options_json(options_json: &str) -> Option<std::path::PathBuf> {
    let value: serde_json::Value = serde_json::from_str(options_json).ok()?;
    let output_dir = value.get("output_dir")?.as_str()?;
    Some(expand_home_dir(output_dir))
}

fn channel_id_from_options_json(options_json: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(options_json).ok()?;
    value
        .get("channel_id")
        .and_then(|channel_id| channel_id.as_str())
        .filter(|channel_id| !channel_id.is_empty())
        .map(|channel_id| channel_id.to_string())
}

fn known_media_extension(path: &std::path::Path) -> Option<String> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    let known = [
        "mp4", "mkv", "webm", "mov", "avi", "mp3", "m4a", "flac", "wav", "opus",
    ];
    known.contains(&ext.as_str()).then_some(ext)
}

fn collect_media_files(root: &std::path::Path, max_depth: usize) -> Vec<std::path::PathBuf> {
    fn visit(
        current: &std::path::Path,
        depth: usize,
        max_depth: usize,
        files: &mut Vec<std::path::PathBuf>,
    ) {
        let Ok(entries) = std::fs::read_dir(current) else {
            return;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            // Skip hidden files/directories (e.g. .DS_Store)
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with('.'))
            {
                continue;
            }
            if path.is_dir() {
                if depth < max_depth {
                    visit(&path, depth + 1, max_depth, files);
                }
                continue;
            }

            if known_media_extension(&path).is_some() {
                files.push(path);
            }
        }
    }

    let mut files = Vec::new();
    if root.exists() {
        visit(root, 0, max_depth, &mut files);
    }
    files
}

fn infer_site(url: &str) -> Option<&'static str> {
    if url.contains("youtube.com/") || url.contains("youtu.be/") {
        Some("YouTube")
    } else {
        None
    }
}

fn file_timestamp_iso(path: &std::path::Path) -> String {
    let ts = std::fs::metadata(path)
        .ok()
        .and_then(|meta| meta.modified().ok())
        .map(chrono::DateTime::<chrono::Utc>::from)
        .unwrap_or_else(chrono::Utc::now);
    ts.to_rfc3339()
}

/// スケジュールの保存先をたどる深さ。
/// スケジュールの保存名は `%(channel)s/%(title)s.%(ext)s`（download.rs の output_template_for）なので、
/// 保存先の直下と、その 1 段下（チャンネル名のフォルダ）だけを見れば足りる。
/// これより深く見ると、利用者が手で整理したフォルダの動画まで取り込んでしまう。
const SCHEDULE_SCAN_DEPTH: usize = 1;

/// SQLite の datetime('now')（"YYYY-MM-DD HH:MM:SS"、UTC）か RFC 3339 を読む。
fn parse_db_timestamp(value: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    if let Ok(naive) = chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S") {
        return Some(naive.and_utc());
    }
    chrono::DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|dt| dt.with_timezone(&chrono::Utc))
}

/// ファイルがスケジュールを作ったあとに作成されたか。
/// スケジュールがダウンロードしたファイルは、スケジュールより前には存在しえない。
/// 作成日時（birthtime）は同じディスクの中で移動しても変わらないので、更新日時より確か。
/// どちらかが分からないときは、取り込まない側に倒す。
fn is_born_after_schedule(
    born_at: Option<std::time::SystemTime>,
    schedule_created_at: &str,
) -> bool {
    let (Some(born_at), Some(created_at)) = (born_at, parse_db_timestamp(schedule_created_at))
    else {
        return false;
    };
    chrono::DateTime::<chrono::Utc>::from(born_at) >= created_at
}

fn reconcile_missing_schedule_downloads(conn: &rusqlite::Connection) -> Result<(), String> {
    let schedules = queries::list_schedules(conn).map_err(|e| format!("DB error: {}", e))?;

    for schedule in schedules {
        let Some(output_dir) = output_dir_from_options_json(&schedule.options_json) else {
            continue;
        };

        let channel_id = channel_id_from_options_json(&schedule.options_json);
        let quality = serde_json::from_str::<serde_json::Value>(&schedule.options_json)
            .ok()
            .and_then(|value| {
                value
                    .get("quality")
                    .and_then(|quality| quality.as_str())
                    .map(str::to_string)
            });

        for file_path in collect_media_files(&output_dir, SCHEDULE_SCAN_DEPTH) {
            let file_path_str = file_path.to_string_lossy().to_string();
            if queries::has_download_for_file_path(conn, &file_path_str)
                .map_err(|e| format!("DB error: {}", e))?
                || queries::is_library_path_ignored(conn, &file_path_str)
                    .map_err(|e| format!("DB error: {}", e))?
            {
                continue;
            }
            let born_at = std::fs::metadata(&file_path)
                .ok()
                .and_then(|meta| meta.created().ok());
            if !is_born_after_schedule(born_at, &schedule.created_at) {
                continue;
            }

            let title = file_path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .map(str::to_string);
            let file_size = std::fs::metadata(&file_path)
                .ok()
                .map(|meta| meta.len() as i64);
            let timestamp = file_timestamp_iso(&file_path);
            let format = known_media_extension(&file_path);

            queries::insert_completed_download(
                conn,
                &schedule.url,
                title.as_deref(),
                Some(schedule.name.as_str()),
                channel_id.as_deref(),
                Some(schedule.url.as_str()),
                infer_site(&schedule.url),
                None,
                format.as_deref(),
                quality.as_deref(),
                None,
                &file_path_str,
                file_size,
                &timestamp,
                &timestamp,
            )
            .map_err(|e| format!("DB error: {}", e))?;
        }
    }

    Ok(())
}

#[tauri::command]
pub async fn list_library(
    status_filter: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<Download>, String> {
    let db = state.db.lock().await;
    reconcile_missing_schedule_downloads(&db)?;
    queries::list_downloads(&db, status_filter.as_deref()).map_err(|e| format!("DB error: {}", e))
}

/// 選んだ記録をライブラリから外す。ファイルは消さない。
#[tauri::command]
pub async fn remove_from_library(
    ids: Vec<i64>,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    let db = state.db.lock().await;
    queries::remove_downloads_from_library(&db, &ids).map_err(|e| format!("DB error: {}", e))
}

#[tauri::command]
pub async fn search_library(
    query: String,
    state: State<'_, AppState>,
) -> Result<Vec<Download>, String> {
    let db = state.db.lock().await;
    queries::search_downloads(&db, &query).map_err(|e| format!("Search error: {}", e))
}

#[tauri::command]
pub async fn toggle_favorite(id: i64, state: State<'_, AppState>) -> Result<bool, String> {
    let db = state.db.lock().await;
    queries::toggle_favorite(&db, id).map_err(|e| format!("DB error: {}", e))
}

#[tauri::command]
pub async fn get_download(id: i64, state: State<'_, AppState>) -> Result<Download, String> {
    let db = state.db.lock().await;
    queries::get_download(&db, id).map_err(|e| format!("DB error: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime};

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ytdown-library-test-{}-{}",
            std::process::id(),
            name
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn touch(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"x").unwrap();
    }

    fn open_db() -> rusqlite::Connection {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch(include_str!("../db/schema.sql"))
            .unwrap();
        conn
    }

    fn add_schedule(conn: &rusqlite::Connection, output_dir: &Path, created_at: &str) {
        let options = serde_json::json!({ "output_dir": output_dir.to_string_lossy() });
        conn.execute(
            "INSERT INTO schedules (name, url, cron_expr, options_json, created_at)
             VALUES ('ch', 'https://www.youtube.com/@ch', '0 9 * * *', ?1, ?2)",
            rusqlite::params![options.to_string(), created_at],
        )
        .unwrap();
    }

    fn library_paths(conn: &rusqlite::Connection) -> Vec<String> {
        let mut stmt = conn
            .prepare("SELECT file_path FROM downloads ORDER BY file_path")
            .unwrap();
        stmt.query_map([], |row| row.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    #[test]
    fn parses_sqlite_and_rfc3339_timestamps() {
        assert!(parse_db_timestamp("2026-11-14 16:13:37").is_some());
        assert!(parse_db_timestamp("2026-11-14T16:13:37+00:00").is_some());
        assert!(parse_db_timestamp("not a date").is_none());
    }

    #[test]
    fn skips_files_created_before_the_schedule() {
        let created = "2026-11-14 16:13:37";
        let schedule_time = parse_db_timestamp(created).unwrap();
        let before = SystemTime::from(schedule_time) - Duration::from_secs(86_400);
        let after = SystemTime::from(schedule_time) + Duration::from_secs(60);

        assert!(!is_born_after_schedule(Some(before), created));
        assert!(is_born_after_schedule(Some(after), created));
        // 作成日時もスケジュールの日時も分からないときは取り込まない
        assert!(!is_born_after_schedule(None, created));
        assert!(!is_born_after_schedule(Some(after), "broken"));
    }

    #[test]
    fn registers_only_the_output_dir_and_its_channel_folders() {
        let root = temp_dir("depth");
        let direct = root.join("direct.mp4");
        let channel = root.join("Channel").join("video.mp4");
        let organized = root.join("A").join("person").join("kept.mp4");
        for path in [&direct, &channel, &organized] {
            touch(path);
        }

        let conn = open_db();
        add_schedule(&conn, &root, "2000-01-01 00:00:00");
        reconcile_missing_schedule_downloads(&conn).unwrap();

        let mut expected = vec![
            channel.to_string_lossy().to_string(),
            direct.to_string_lossy().to_string(),
        ];
        expected.sort();
        assert_eq!(library_paths(&conn), expected);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn removed_entries_stay_removed_and_keep_their_files() {
        let root = temp_dir("remove");
        let file = root.join("Channel").join("video.mp4");
        touch(&file);

        let conn = open_db();
        add_schedule(&conn, &root, "2000-01-01 00:00:00");
        reconcile_missing_schedule_downloads(&conn).unwrap();
        let id: i64 = conn
            .query_row("SELECT id FROM downloads", [], |row| row.get(0))
            .unwrap();

        let removed = queries::remove_downloads_from_library(&conn, &[id, 999_999]).unwrap();
        assert_eq!(removed, 1);
        assert!(file.exists(), "リストから外してもファイルは残る");

        // ライブラリを開き直しても、取り込み処理が登録し直さない
        reconcile_missing_schedule_downloads(&conn).unwrap();
        assert!(library_paths(&conn).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn removed_path_matches_even_if_recorded_with_a_double_slash() {
        let root = temp_dir("double-slash");
        let file = root.join("Channel").join("video.mp4");
        touch(&file);
        // yt-dlp が表示したパスをそのまま記録した場合（保存先の末尾の / が重なる）
        let recorded = format!("{}//Channel/video.mp4", root.to_string_lossy());

        let conn = open_db();
        add_schedule(&conn, &root, "2000-01-01 00:00:00");
        queries::insert_completed_download(
            &conn,
            "u",
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            &recorded,
            None,
            "2026-01-01T00:00:00Z",
            "2026-01-01T00:00:00Z",
        )
        .unwrap();
        let id: i64 = conn
            .query_row("SELECT id FROM downloads", [], |row| row.get(0))
            .unwrap();
        queries::remove_downloads_from_library(&conn, &[id]).unwrap();

        reconcile_missing_schedule_downloads(&conn).unwrap();
        assert!(library_paths(&conn).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    fn add_download(conn: &rusqlite::Connection, path: &str) -> i64 {
        let at = "2026-01-01T00:00:00Z";
        queries::insert_completed_download(
            conn, "u", None, None, None, None, None, None, None, None, None, path, None, at, at,
        )
        .unwrap()
    }

    #[test]
    fn does_not_import_a_file_already_recorded_with_another_spelling() {
        let root = temp_dir("spelling");
        let file = root.join("Channel").join("video.mp4");
        touch(&file);

        let conn = open_db();
        // yt-dlp collapses `//` in the path it reports, but the schedule keeps it as configured
        add_download(&conn, &file.to_string_lossy());
        let output_dir = root
            .to_string_lossy()
            .replace("ytdown-library", "/ytdown-library");
        assert!(output_dir.contains("//"));
        add_schedule(&conn, Path::new(&output_dir), "2000-01-01 00:00:00");

        reconcile_missing_schedule_downloads(&conn).unwrap();
        assert_eq!(
            library_paths(&conn),
            vec![file.to_string_lossy().to_string()]
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    // Downloading the same video again leaves two records pointing to one file
    #[test]
    fn knows_when_another_record_uses_the_same_file() {
        let conn = open_db();
        let first = add_download(&conn, "/v/Channel/video.mp4");
        assert!(
            !queries::is_file_used_by_other_downloads(&conn, first, "/v/Channel/video.mp4")
                .unwrap()
        );

        let second = add_download(&conn, "/v/Channel/video.mp4");
        add_download(&conn, "/v/Channel/other.mp4");
        assert!(
            queries::is_file_used_by_other_downloads(&conn, first, "/v/Channel/video.mp4").unwrap()
        );
        assert!(
            queries::is_file_used_by_other_downloads(&conn, second, "/v//Channel/video.mp4")
                .unwrap()
        );
        assert!(
            !queries::is_file_used_by_other_downloads(&conn, second, "/v/Channel/none.mp4")
                .unwrap()
        );
    }

    #[test]
    fn does_not_remove_downloads_that_are_still_running() {
        let conn = open_db();
        let id = queries::insert_download(
            &conn, "u", None, None, None, None, None, None, None, None, None,
        )
        .unwrap();
        queries::update_download_status(&conn, id, "downloading").unwrap();

        assert_eq!(
            queries::remove_downloads_from_library(&conn, &[id]).unwrap(),
            0
        );
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM downloads", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }
}

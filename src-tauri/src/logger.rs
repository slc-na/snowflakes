use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static LOG_LOCK: Mutex<()> = Mutex::new(());

pub fn init(log_dir: PathBuf) {
    if let Err(e) = fs::create_dir_all(&log_dir) {
        eprintln!("Failed to create log directory {:?}: {}", log_dir, e);
    }
    let path = log_dir.join("log.txt");
    println!("API log file: {}", path.display());
    let _ = LOG_PATH.set(path);
}

pub fn log(message: &str) {
    write_entry(&log_path(), "LOG", message);
}

pub fn warning(message: &str) {
    write_entry(&log_path(), "WARNING", message);
}

pub fn error(message: &str) {
    write_entry(&log_path(), "ERROR", message);
}

fn log_path() -> PathBuf {
    LOG_PATH
        .get()
        .cloned()
        .unwrap_or_else(|| PathBuf::from("log.txt"))
}

fn write_entry(path: &Path, level: &str, message: &str) {
    let _guard = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    let clean = message.replace(['\r', '\n'], " ");
    let line = format!("[{}] [{}] {}\n", utc_timestamp(), level, clean);
    match OpenOptions::new().create(true).append(true).open(path) {
        Ok(mut file) => {
            if let Err(e) = file.write_all(line.as_bytes()) {
                eprintln!("Failed to write to {:?}: {}", path, e);
            }
        }
        Err(e) => eprintln!("Failed to open {:?}: {}", path, e),
    }
}

fn utc_timestamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format_utc_timestamp(secs)
}

fn format_utc_timestamp(secs: u64) -> String {
    let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
    let (h, m, s) = (rem / 3_600, (rem % 3_600) / 60, rem % 60);
    // Howard Hinnant's civil_from_days algorithm (days since 1970-01-01)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + if mo <= 2 { 1 } else { 0 };
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_known_utc_timestamps() {
        assert_eq!(format_utc_timestamp(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_utc_timestamp(1_709_208_305), "2024-02-29T12:05:05Z");
        assert_eq!(format_utc_timestamp(1_767_225_599), "2025-12-31T23:59:59Z");
    }

    #[test]
    fn writes_log_warning_and_error_lines_to_file() {
        let dir = std::env::temp_dir().join(format!(
            "snowflakes_logger_test_{}",
            std::process::id()
        ));
        let path = dir.join("log.txt");
        let _ = fs::remove_file(&path);

        write_entry(&path, "LOG", "GET https://example.com/api - 200 OK");
        write_entry(&path, "WARNING", "GET https://example.com/api - 401\nretrying");
        write_entry(&path, "ERROR", "POST https://example.com/api - 500");

        let content = fs::read_to_string(&path).expect("log file should exist");
        let lines: Vec<&str> = content.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains("] [LOG] GET https://example.com/api - 200 OK"));
        assert!(lines[1].contains("] [WARNING] GET https://example.com/api - 401 retrying"));
        assert!(lines[2].contains("] [ERROR] POST https://example.com/api - 500"));

        let _ = fs::remove_dir_all(&dir);
    }
}

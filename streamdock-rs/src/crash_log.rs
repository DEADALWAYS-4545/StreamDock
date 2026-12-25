use std::backtrace::Backtrace;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use chrono::Local;

use crate::models::{CrashLogEntry, CrashSeverity};

const MAX_STORED_ENTRIES: usize = 1000;

static SHARED_LOGGER: OnceLock<Arc<CrashLogService>> = OnceLock::new();

pub struct CrashLogService {
    crash_log_path: PathBuf,
    debug_log_path: PathBuf,
    entries: Mutex<Vec<CrashLogEntry>>,
    debug_enabled: AtomicBool,
}

impl CrashLogService {
    pub fn shared() -> Arc<Self> {
        SHARED_LOGGER
            .get_or_init(|| Arc::new(Self::new()))
            .clone()
    }

    pub fn with_base_dir(base_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&base_dir);
        let crash_log_path = base_dir.join("crash_logs.jsonl");
        let debug_log_path = base_dir.join("debug.log");
        let service = Self {
            crash_log_path,
            debug_log_path,
            entries: Mutex::new(Vec::new()),
            debug_enabled: AtomicBool::new(true),
        };
        service.load_existing();
        service
    }

    fn new() -> Self {
        let service = Self::with_base_dir(streamdock_base_dir());
        service.write_debug_raw(&format!(
            "\n--- NEW SESSION STARTED AT {} ---",
            Local::now().format("%Y-%m-%d %H:%M:%S")
        ));
        service
    }

    pub fn install_panic_hook() {
        let logger = Self::shared();
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "Unknown panic payload".to_string()
            };

            let location = info
                .location()
                .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
                .unwrap_or_else(|| "unknown location".to_string());

            let backtrace = Backtrace::force_capture().to_string();
            let entry = CrashLogEntry::new(
                CrashSeverity::Crash,
                "PanicHook",
                msg,
                Some("RustPanic".to_string()),
                Some(backtrace),
                Some(format!("Location={location}")),
            );
            logger.record_entry(entry);
            previous(info);
        }));
    }

    pub fn set_debug_enabled(&self, enabled: bool) {
        self.debug_enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn log_info(&self, tag: &str, message: &str) {
        if !self.debug_enabled.load(Ordering::Relaxed) {
            return;
        }
        self.write_debug_raw(&format!("[{tag}] {message}"));
    }

    pub fn record_warning(&self, source: &str, message: &str, context: Option<String>) {
        self.write_debug_raw(&format!("[{source}] WARNING: {message}"));
        let entry = CrashLogEntry::new(
            CrashSeverity::Warning,
            source,
            message,
            None,
            None,
            context,
        );
        self.record_entry(entry);
    }

    pub fn record_error(
        &self,
        source: &str,
        message: &str,
        exception_type: Option<&str>,
        context: Option<String>,
    ) {
        self.write_debug_raw(&format!("[{source}] ERROR: {message}"));
        let bt = Backtrace::capture();
        let stack = if bt.status() == std::backtrace::BacktraceStatus::Captured {
            Some(bt.to_string())
        } else {
            None
        };
        let entry = CrashLogEntry::new(
            CrashSeverity::Error,
            source,
            message,
            exception_type.map(|s| s.to_string()),
            stack,
            context,
        );
        self.record_entry(entry);
    }

    pub fn record_crash(
        &self,
        source: &str,
        message: &str,
        exception_type: Option<&str>,
        context: Option<String>,
    ) {
        self.write_debug_raw(&format!("[{source}] CRASH: {message}"));
        let bt = Backtrace::force_capture().to_string();
        let entry = CrashLogEntry::new(
            CrashSeverity::Crash,
            source,
            message,
            exception_type.map(|s| s.to_string()),
            Some(bt),
            context,
        );
        self.record_entry(entry);
    }

    pub fn record_entry(&self, entry: CrashLogEntry) {
        if let Ok(mut guard) = self.entries.lock() {
            guard.push(entry.clone());
            if guard.len() > MAX_STORED_ENTRIES {
                let drop_count = guard.len() - MAX_STORED_ENTRIES;
                guard.drain(0..drop_count);
            }
            if let Ok(line) = serde_json::to_string(&entry) {
                if let Ok(mut file) = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&self.crash_log_path)
                {
                    let _ = writeln!(file, "{line}");
                }
            }
        }
    }

    pub fn get_entries(&self) -> Vec<CrashLogEntry> {
        let Ok(guard) = self.entries.lock() else {
            return Vec::new();
        };
        let mut list = guard.clone();
        list.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        list
    }

    pub fn counts(&self) -> (usize, usize, usize) {
        let Ok(guard) = self.entries.lock() else {
            return (0, 0, 0);
        };
        let crashes = guard
            .iter()
            .filter(|e| e.severity == CrashSeverity::Crash)
            .count();
        let errors = guard
            .iter()
            .filter(|e| e.severity == CrashSeverity::Error)
            .count();
        let warnings = guard
            .iter()
            .filter(|e| e.severity == CrashSeverity::Warning)
            .count();
        (crashes, errors, warnings)
    }

    pub fn clear(&self) {
        if let Ok(mut guard) = self.entries.lock() {
            guard.clear();
            let _ = fs::write(&self.crash_log_path, "");
        }
    }

    pub fn logs_size_bytes(&self) -> u64 {
        let d = fs::metadata(&self.debug_log_path)
            .map(|m| m.len())
            .unwrap_or(0);
        let c = fs::metadata(&self.crash_log_path)
            .map(|m| m.len())
            .unwrap_or(0);
        d + c
    }

    pub fn export_crash_report(&self, dest: &Path) -> Result<(), String> {
        let entries = self.get_entries();
        let (crashes, errors, warnings) = self.counts();
        let mut out = String::new();
        out.push_str("============================================================\n");
        out.push_str("StreamDock Crash & Diagnostic Report\n");
        out.push_str(&format!(
            "Generated: {}\n",
            Local::now().format("%Y-%m-%d %H:%M:%S")
        ));
        out.push_str(&format!("Version: {}\n", env!("CARGO_PKG_VERSION")));
        out.push_str(&format!(
            "Total Entries: {} (Crashes: {}, Errors: {}, Warnings: {})\n",
            entries.len(),
            crashes,
            errors,
            warnings
        ));
        out.push_str("============================================================\n\n");

        if entries.is_empty() {
            out.push_str("No crash or error entries recorded.\n");
        } else {
            for entry in entries {
                out.push_str(&entry.format_full_report());
                out.push_str("------------------------------------------------------------\n");
            }
        }

        fs::write(dest, out).map_err(|e| format!("Failed to write crash report: {e}"))
    }

    pub fn export_full_logs(&self, dest: &Path) -> Result<(), String> {
        let temp = std::env::temp_dir().join("streamdock_crash_export_tmp.txt");
        self.export_crash_report(&temp)?;
        let mut out = fs::read_to_string(&temp).unwrap_or_default();
        let _ = fs::remove_file(&temp);
        out.push_str("\n================ DEBUG LOG ================\n");
        if let Ok(debug_txt) = fs::read_to_string(&self.debug_log_path) {
            out.push_str(&debug_txt);
        } else {
            out.push_str("(No debug.log found)\n");
        }
        fs::write(dest, out).map_err(|e| format!("Failed to write full logs: {e}"))
    }

    fn load_existing(&self) {
        let Ok(content) = fs::read_to_string(&self.crash_log_path) else {
            return;
        };
        let Ok(mut guard) = self.entries.lock() else {
            return;
        };
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(entry) = serde_json::from_str::<CrashLogEntry>(trimmed) {
                guard.push(entry);
            }
        }
        if guard.len() > MAX_STORED_ENTRIES {
            let drop_count = guard.len() - MAX_STORED_ENTRIES;
            guard.drain(0..drop_count);
        }
    }

    fn write_debug_raw(&self, msg: &str) {
        let ts = Local::now().format("%H:%M:%S%.3f");
        let tid = unsafe { windows::Win32::System::Threading::GetCurrentThreadId() };
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.debug_log_path)
        {
            let _ = writeln!(file, "[{ts}][T{tid}] {msg}");
        }
    }
}

pub fn streamdock_base_dir() -> PathBuf {
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    local_app_data.join("StreamDock")
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn records_persists_exports_and_clears_crash_logs() {
        let temp_dir = std::env::temp_dir().join(format!("sd_crash_test_{}", Uuid::new_v4()));
        let svc = CrashLogService::with_base_dir(temp_dir.clone());

        svc.record_error(
            "TestSource",
            "First test error",
            Some("TestError"),
            Some("details-1".to_string()),
        );
        svc.record_crash(
            "TestCrash",
            "Simulated fatal failure",
            Some("TestPanic"),
            Some("Stack line 1".to_string()),
        );
        assert_eq!(svc.get_entries().len(), 2);
        assert_eq!(svc.counts(), (1, 1, 0));

        // Reload from disk to verify JSONL persistence
        let reloaded = CrashLogService::with_base_dir(temp_dir.clone());
        assert_eq!(reloaded.get_entries().len(), 2);

        let report_path = temp_dir.join("report.txt");
        reloaded.export_crash_report(&report_path).expect("export report");
        let report_text = fs::read_to_string(&report_path).expect("read report");
        assert!(report_text.contains("Simulated fatal failure"));
        assert!(report_text.contains("First test error"));

        reloaded.clear();
        assert_eq!(reloaded.get_entries().len(), 0);
        let _ = fs::remove_dir_all(&temp_dir);
    }
}

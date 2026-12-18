// SPDX-License-Identifier: Apache-2.0
//! Crash reports and recovery marker creation.

use std::panic;
use std::path::{Path, PathBuf};
use std::sync::Once;

static INSTALL: Once = Once::new();

pub fn install(state_dir: &Path) {
    let state_dir = state_dir.to_path_buf();
    INSTALL.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            let report = crash_report(info);
            let _ = write_crash_report(&state_dir, &report);
            previous(info);
        }));
    });
}

pub fn crash_report_path(state_dir: &Path) -> PathBuf {
    state_dir.join("crash-report.txt")
}

fn write_crash_report(state_dir: &Path, report: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(state_dir)?;
    std::fs::write(crash_report_path(state_dir), report)
}

fn crash_report(info: &panic::PanicHookInfo<'_>) -> String {
    let payload = if let Some(message) = info.payload().downcast_ref::<&str>() {
        (*message).to_owned()
    } else if let Some(message) = info.payload().downcast_ref::<String>() {
        message.clone()
    } else {
        "unknown panic".to_owned()
    };
    let location = info
        .location()
        .map(|location| {
            format!(
                "{}:{}:{}",
                location.file(),
                location.line(),
                location.column()
            )
        })
        .unwrap_or_else(|| "unknown location".to_owned());
    format!(
        "localcode crash report\nversion={}\nos={}\nlocation={location}\npayload={payload}\nbacktrace={}\n",
        crate::version::VERSION,
        std::env::consts::OS,
        std::backtrace::Backtrace::capture()
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn crash_report_is_in_state_directory() {
        let path = super::crash_report_path(std::path::Path::new("/state"));
        assert_eq!(path, std::path::Path::new("/state/crash-report.txt"));
    }
}

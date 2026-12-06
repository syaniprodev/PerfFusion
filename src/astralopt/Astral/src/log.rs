// Copyright (C) 2026 Zexshia
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.
//
// log.rs - daemon logger: file + logcat, both written through raw C calls.
//
//   * file:    /data/adb/.config/AstralOpt/daemon.log, prefixed with local
//              timestamp (YYYY-MM-DD HH:MM:SS.mmm) and level (INFO/WARN/ERROR),
//              rotated to daemon.log.old after LOG_MAX_BYTES
//              (one previous generation kept).
//   * logcat:  __android_log_write() with tag "AstralOpt".
//
// The actual C bindings live in crate::android_ffi; this module is the only
// place that calls them for logging. The file paths are parameters under the
// hood (see emit_to) so the rotation/append logic stays testable.

use crate::android_ffi as ffi;
use std::borrow::Cow;
use std::ffi::{c_long, c_void, CString};
use std::io;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub const LOG_PATH: &str = "/data/adb/.config/AstralOpt/daemon.log";
pub const LOG_OLD_PATH: &str = "/data/adb/.config/AstralOpt/daemon.log.old";
const LOG_MAX_BYTES: i64 = 1024 * 1024;

/// logcat tag.
const TAG: &str = "AstralOpt";

static LOG_LOCK: Mutex<()> = Mutex::new(());

fn format_timestamp() -> String {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = dur.as_secs() as c_long;
    let millis = dur.subsec_millis();
    let mut tm = ffi::Tm::zeroed();
    let res = unsafe { ffi::localtime_r(&secs, &mut tm) };
    if res.is_null() {
        return format!("1970-01-01 00:00:00.{millis:03}");
    }
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec,
        millis,
    )
}

fn level_str(prio: i32) -> &'static str {
    match prio {
        ffi::ANDROID_LOG_WARN => "WARN",
        ffi::ANDROID_LOG_ERROR => "ERROR",
        _ => "INFO",
    }
}

/// Writes the whole buffer, retrying short writes and EINTR.
fn write_all(fd: i32, mut buf: &[u8]) {
    while !buf.is_empty() {
        let n = unsafe { ffi::write(fd, buf.as_ptr().cast::<c_void>(), buf.len()) };
        if n > 0 {
            buf = &buf[n as usize..];
            continue;
        }
        if n < 0 && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
            continue;
        }
        break; // real error (EIO, ENOSPC, ...) -- drop the rest of the line
    }
}

/// Opens `path` in append mode; returns (fd, current size).
/// Size comes from lseek(SEEK_END): O_APPEND fds start at offset 0, so
/// SEEK_CUR would always report an empty file (and needs no struct stat).
fn open_log(path: &CString) -> Option<(i32, i64)> {
    let fd = unsafe {
        ffi::open(
            path.as_ptr(),
            ffi::O_WRONLY | ffi::O_CREAT | ffi::O_APPEND | ffi::O_CLOEXEC,
            ffi::LOG_FILE_MODE,
        )
    };
    if fd < 0 {
        return None;
    }
    let size = unsafe { ffi::lseek(fd, 0, ffi::SEEK_END) };
    Some((fd, if size < 0 { 0 } else { size }))
}

/// Rotates `path` -> `old` (keeps one previous generation).
fn rotate(path: &CString, old: &CString, size: i64) {
    if size <= LOG_MAX_BYTES {
        return;
    }
    unsafe { ffi::rename(path.as_ptr(), old.as_ptr()) };
}

fn to_logcat(prio: i32, msg: &str) {
    // CString::new() fails on interior NUL; never let that panic in a daemon.
    let Ok(tag) = CString::new(TAG) else { return };
    let Ok(text) = CString::new(msg.as_bytes()) else { return };
    unsafe { ffi::__android_log_write(prio, tag.as_ptr(), text.as_ptr()) };
}

/// One log record: logcat first (never blocks on our file), then the file.
fn emit_to(path: &str, old_path: &str, prio: i32, msg: &str) {
    // NUL would truncate the logcat C string and looks broken in the file;
    // escape it instead of dropping the record.
    let msg: Cow<'_, str> = match msg.find('\0') {
        Some(_) => Cow::Owned(msg.replace('\0', "\\0")),
        None => Cow::Borrowed(msg),
    };
    let msg = msg.as_ref();

    to_logcat(prio, msg);

    let _guard = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let line = format!("{} {} {}\n", format_timestamp(), level_str(prio), msg);
    let (Ok(path), Ok(old_path)) = (CString::new(path), CString::new(old_path)) else {
        return;
    };
    let Some((mut fd, size)) = open_log(&path) else {
        return;
    };

    if size > LOG_MAX_BYTES {
        unsafe { ffi::close(fd) };
        rotate(&path, &old_path, size);
        match open_log(&path) {
            Some((new_fd, _)) => fd = new_fd,
            None => return,
        }
    }

    write_all(fd, line.as_bytes());
    unsafe { ffi::close(fd) };
}

fn emit(prio: i32, msg: &str) {
    emit_to(LOG_PATH, LOG_OLD_PATH, prio, msg);
}

pub fn info(args: std::fmt::Arguments) {
    emit(ffi::ANDROID_LOG_INFO, &format!("{args}"));
}

pub fn warn(args: std::fmt::Arguments) {
    emit(ffi::ANDROID_LOG_WARN, &format!("{args}"));
}

pub fn error(args: std::fmt::Arguments) {
    emit(ffi::ANDROID_LOG_ERROR, &format!("{args}"));
}

/// `logln!("astralopt: {} cores", n);` -- info level, file + logcat.
#[macro_export]
macro_rules! logln {
    ($($arg:tt)*) => {
        $crate::log::info(format_args!($($arg)*))
    };
}

/// Same as logln! but logged at WARN priority.
#[macro_export]
macro_rules! logwarn {
    ($($arg:tt)*) => {
        $crate::log::warn(format_args!($($arg)*))
    };
}

/// Same as logln! but logged at ERROR priority.
#[macro_export]
macro_rules! logerr {
    ($($arg:tt)*) => {
        $crate::log::error(format_args!($($arg)*))
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Temp dir per test; Android/Termux has no /tmp, so use CWD's target/.
    fn tmp_paths(name: &str) -> (String, String, std::path::PathBuf) {
        let dir = std::env::current_dir()
            .unwrap()
            .join("target")
            .join("logtest")
            .join(name);
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        (dir.join("daemon.log").to_string_lossy().into_owned(),
         dir.join("daemon.log.old").to_string_lossy().into_owned(),
         dir)
    }

    #[test]
    fn appends_timestamp_and_level_prefixed_lines() {
        let (log, old, dir) = tmp_paths("append");
        emit_to(&log, &old, ffi::ANDROID_LOG_INFO, "hello");
        emit_to(&log, &old, ffi::ANDROID_LOG_WARN, "careful");
        emit_to(&log, &old, ffi::ANDROID_LOG_ERROR, "boom");

        let content = fs::read_to_string(&log).unwrap();
        let lines: Vec<&str> = content.lines().collect();
        assert_eq!(lines.len(), 3);

        // Expected format: "YYYY-MM-DD HH:MM:SS.mmm LEVEL msg"
        for l in &lines {
            let b = l.as_bytes();
            assert!(b.len() > 24, "line too short: {l}");
            assert_eq!(b[4], b'-', "missing year-month '-': {l}");
            assert_eq!(b[7], b'-', "missing month-day '-': {l}");
            assert_eq!(b[10], b' ', "missing date-time space: {l}");
            assert_eq!(b[13], b':', "missing hour-min ':': {l}");
            assert_eq!(b[16], b':', "missing min-sec ':': {l}");
            assert_eq!(b[19], b'.', "missing sec-ms '.': {l}");
            assert_eq!(b[23], b' ', "missing ms-level space: {l}");
        }
        assert!(lines[0].ends_with(" INFO hello"), "got: {}", lines[0]);
        assert!(lines[1].ends_with(" WARN careful"), "got: {}", lines[1]);
        assert!(lines[2].ends_with(" ERROR boom"), "got: {}", lines[2]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn does_not_rotate_below_limit() {
        let (log, old, dir) = tmp_paths("norotate");
        fs::write(&log, vec![b'x'; 1024]).unwrap();

        emit_to(&log, &old, ffi::ANDROID_LOG_INFO, "small");

        assert!(fs::metadata(&old).is_err(), "rotated although under limit");
        assert!(fs::read_to_string(&log).unwrap().ends_with("small\n"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn rotates_when_over_limit_and_keeps_one_generation() {
        let (log, old, dir) = tmp_paths("rotate");
        let over = vec![b'x'; (LOG_MAX_BYTES + 1) as usize];
        fs::write(&log, &over).unwrap();

        emit_to(&log, &old, ffi::ANDROID_LOG_INFO, "after rotation");

        // previous content moved to .old, fresh file holds just the new line
        assert_eq!(fs::metadata(&old).unwrap().len(), over.len() as u64);
        let fresh = fs::read_to_string(&log).unwrap();
        assert!(fresh.ends_with("after rotation\n"));
        assert_eq!(fresh.lines().count(), 1);

        // second rotation replaces the single old generation
        fs::write(&log, vec![b'y'; (LOG_MAX_BYTES + 1) as usize]).unwrap();
        emit_to(&log, &old, ffi::ANDROID_LOG_INFO, "second");
        assert!(fs::read_to_string(&old).unwrap().starts_with('y'));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn missing_dir_is_silent() {
        let (_log, old, dir) = tmp_paths("missing");
        let missing = format!("{}/no/such/dir/daemon.log", dir.display());
        // must not panic; logcat still gets the line
        emit_to(&missing, &old, ffi::ANDROID_LOG_INFO, "lost");
        assert!(fs::metadata(&missing).is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn interior_nul_is_escaped_not_dropped() {
        let (log, old, dir) = tmp_paths("nul");
        emit_to(&log, &old, ffi::ANDROID_LOG_INFO, "a\0b");
        let content = fs::read_to_string(&log).unwrap();
        assert!(content.ends_with("a\\0b\n"), "got: {content:?}");
        let _ = fs::remove_dir_all(dir);
    }
}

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
// codes.rs - binder transaction code cache + native VDEX/DEX resolver.
//
// Only resolves the minimal set of Android framework transaction codes needed
// by AstralOpt's native game monitor.

use std::ffi::CString;
use std::fs;
use std::sync::OnceLock;
use std::time::Instant;

use crate::{logerr, logln, logwarn};

pub struct Codes {
    pub reg_observer: u32,
    pub fg_activities: u32,
    pub proc_started: u32,
    pub proc_died: u32,
    pub pm_name_for_uid: u32,
    pub focused_task: u32,
}

static CODES: OnceLock<Codes> = OnceLock::new();

pub fn codes() -> Option<&'static Codes> {
    CODES.get()
}

pub fn set_codes(c: Codes) {
    let _ = CODES.set(c);
}

const Q: [&str; 6] = [
    "android.app.IActivityManager.Stub::TRANSACTION_registerProcessObserver",
    "android.app.IProcessObserver.Stub::TRANSACTION_onForegroundActivitiesChanged",
    "android.app.IProcessObserver.Stub::TRANSACTION_onProcessStarted",
    "android.app.IProcessObserver.Stub::TRANSACTION_onProcessDied",
    "android.content.pm.IPackageManager.Stub::TRANSACTION_getNameForUid",
    "android.app.IActivityTaskManager.Stub::TRANSACTION_getFocusedRootTaskInfo",
];

// Android 10-11 name for getFocusedRootTaskInfo.
const FOCUSED_STACK_Q: &str =
    "android.app.IActivityTaskManager.Stub::TRANSACTION_getFocusedStackInfo";

fn prop(k: &str) -> String {
    #[cfg(target_os = "android")]
    {
        let Ok(cname) = CString::new(k) else {
            return String::new();
        };
        let mut buf = [0u8; 92];
        let len = unsafe {
            crate::android_ffi::__system_property_get(
                cname.as_ptr(),
                buf.as_mut_ptr() as *mut std::ffi::c_char,
            )
        };
        if len > 0 {
            let n = (len as usize).min(buf.len());
            return String::from_utf8_lossy(&buf[..n]).trim().to_string();
        }
        String::new()
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = CString::new(k);
        String::new()
    }
}

fn parse_codes(text: &str) -> Option<Codes> {
    let get = |q: &str| {
        text.lines()
            .find_map(|l| {
                let (k, v) = l.rsplit_once(' ')?;
                if k == q { v.parse::<u32>().ok() } else { None }
            })
            .unwrap_or(0)
    };
    let c = Codes {
        reg_observer: get(Q[0]),
        fg_activities: get(Q[1]),
        proc_started: get(Q[2]),
        proc_died: get(Q[3]),
        pm_name_for_uid: get(Q[4]),
        focused_task: {
            let root = get(Q[5]);
            if root != 0 { root } else { get(FOCUSED_STACK_Q) }
        },
    };
    // We need at least either the IProcessObserver set OR focused_task to track focus.
    let observer_ok = c.reg_observer != 0 && c.fg_activities != 0 && c.proc_died != 0;
    (observer_ok || c.focused_task != 0).then_some(c)
}

fn cache_marker(legacy_focus: bool) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |s: &str| {
        for b in s.as_bytes() {
            h ^= *b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for q in Q.iter() {
        feed(q);
    }
    if legacy_focus {
        feed(FOCUSED_STACK_Q);
    }
    format!("#{:016x}", h)
}

pub fn load_codes(config_dir: &str) -> Option<Codes> {
    let sdk = prop("ro.build.version.sdk");
    let inc: String = prop("ro.build.version.incremental")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let cache = format!("{config_dir}/codes.{sdk}.{inc}");

    let legacy_focus = sdk.parse::<u32>().map(|v| v < 31).unwrap_or(false);
    let mut queries: Vec<&'static str> = Q.to_vec();
    if legacy_focus {
        queries.push(FOCUSED_STACK_Q);
    }

    let marker = cache_marker(legacy_focus);
    if let Ok(text) = fs::read_to_string(&cache)
        && text.lines().next().map(|l| l.trim()) == Some(marker.as_str())
        && let Some(c) = parse_codes(&text)
    {
        logln!(
            "astralopt: transaction codes from cache (reg={} fg={} died={} pm={} focus={})",
            c.reg_observer,
            c.fg_activities,
            c.proc_died,
            c.pm_name_for_uid,
            c.focused_task
        );
        return Some(c);
    }

    let t0 = Instant::now();
    let out = crate::dex::resolve_queries(&queries);
    let Some(c) = parse_codes(&out) else {
        logerr!("astralopt: native VDEX/DEX resolver could not find required transaction codes");
        return None;
    };

    let cached = format!("{marker}\n{out}");
    if let Err(e) = fs::write(&cache, cached) {
        logwarn!("astralopt: failed to save codes cache {cache}: {e}");
    }
    logln!(
        "astralopt: resolved transaction codes in {} ms (reg={} fg={} died={} pm={} focus={})",
        t0.elapsed().as_millis(),
        c.reg_observer,
        c.fg_activities,
        c.proc_died,
        c.pm_name_for_uid,
        c.focused_task
    );
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_root_and_legacy_focus_codes() {
        let out = format!(
            "{} 10\n{} 1\n{} 3\n{} 42\n",
            Q[0], Q[1], Q[3], FOCUSED_STACK_Q
        );
        let c = parse_codes(&out).unwrap();
        assert_eq!(c.reg_observer, 10);
        assert_eq!(c.fg_activities, 1);
        assert_eq!(c.proc_died, 3);
        assert_eq!(c.focused_task, 42);
    }

    #[test]
    fn root_task_wins_over_legacy_stack() {
        let out = format!("{} 41\n{} 42\n", Q[5], FOCUSED_STACK_Q);
        let c = parse_codes(&out).unwrap();
        assert_eq!(c.focused_task, 41);
    }
}

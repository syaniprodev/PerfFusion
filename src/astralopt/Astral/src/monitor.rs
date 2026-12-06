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
// monitor.rs - native Binder game monitor (replaces systemmonitor APK).
//
// Tracks exactly one active game at a time with the same 3-phase lifecycle as
// the old Java monitor:
//   1. FOREGROUND PHASE: when nothing is tracked, every foreground app is
//      checked with `game_detect::is_game_app()`. The first Game-category app
//      seen becomes the tracked game.
//   2. BACKGROUND PHASE: once a game is tracked, non-game apps coming to
//      foreground do NOT clear it; switching to a *different* game replaces it.
//   3. CLEAR: the tracked game is cleared only when its processes are gone.
//
// Observation sources (zero JVM, zero shell fork):
//   - IProcessObserver registered with ActivityManager via libbinder_ndk
//   - Light focused-root-task poll (IActivityTaskManager.getFocusedRootTaskInfo)
//     to catch missed AMS callbacks (e.g. partial home gesture)
//   - Initial /proc seed on startup (picks up an already-running game)
//
// The active game is kept in memory for main.rs and mirrored atomically to
// `/data/adb/.config/AstralOpt/gameinfo` on change for inspection/debugging.

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use crate::binder::{self, P};
use crate::codes::{codes, load_codes, set_codes};
use crate::game_detect::is_game_app;
use crate::gameinfo::{find_pids, GameInfo, GAMEINFO_PATH};
use crate::{logerr, logln, logwarn};

const FOCUS_POLL_MS: u64 = 1500;
const PROC_SCAN_MIN_SEC: u64 = 5;
const MAX_UID_CACHE: usize = 512;

/// True for user-installed / normal app UIDs (appId >= FIRST_APPLICATION_UID = 10000).
fn is_app_uid(uid: i32) -> bool {
    uid >= 0 && (uid % 100_000) >= 10_000
}

// ---------------- Shared Monitor State ----------------

struct TrackedState {
    active: Option<GameInfo>,
    last_written: String,
    procs: HashMap<i32, (String, i32)>, // pid -> (pkg, uid)
}

impl TrackedState {
    fn new() -> Self {
        Self {
            active: None,
            last_written: String::new(),
            procs: HashMap::new(),
        }
    }
}

static STATE: LazyLock<Mutex<TrackedState>> = LazyLock::new(|| Mutex::new(TrackedState::new()));
static PM_BINDER: OnceLock<usize> = OnceLock::new();
static UID_CACHE: LazyLock<Mutex<HashMap<i32, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static AM_DIED: AtomicBool = AtomicBool::new(false);

enum Event {
    Foreground { pid: i32, uid: i32 },
    Started { pid: i32, uid: i32, pkg: String },
    Died { pid: i32 },
}

static TX: OnceLock<Sender<Event>> = OnceLock::new();

fn send_event(ev: Event) {
    if let Some(tx) = TX.get() {
        let _ = tx.send(ev);
    }
}

/// Returns the currently tracked game (if still alive). Clears state and
/// `gameinfo` if the tracked game's processes have all exited.
pub fn active_game() -> Option<GameInfo> {
    let tracked = {
        let g = STATE.lock().unwrap_or_else(|e| e.into_inner());
        g.active.clone()
    }?;

    if find_pids(&tracked.pkg).is_empty() {
        clear_tracked_if_matches(&tracked.pkg);
        return None;
    }
    Some(tracked)
}

fn clear_tracked_if_matches(pkg: &str) {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    if g.active.as_ref().is_some_and(|a| a.pkg == pkg) {
        g.active = None;
        sync_gameinfo_locked(&mut g, "");
    }
}

fn on_foreground_app(pkg: &str, pid: i32, uid: i32) {
    // Quick check under lock: if this is already the tracked game, just refresh pid/uid.
    {
        let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ref mut cur) = g.active {
            if cur.pkg == pkg {
                if cur.pid != pid || cur.uid != uid {
                    cur.pid = pid;
                    cur.uid = uid;
                    let line = format!("{pkg} {pid} {uid}\n");
                    sync_gameinfo_locked(&mut g, &line);
                }
                return;
            }
        }
    }

    // Outside lock: classify whether this package is a game (cached after first lookup).
    if !is_game_app(pkg) {
        return;
    }

    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let switched = g
        .active
        .as_ref()
        .is_none_or(|cur| cur.pkg != pkg || cur.pid != pid || cur.uid != uid);
    if switched {
        g.active = Some(GameInfo {
            pkg: pkg.to_string(),
            pid,
            uid,
        });
        let line = format!("{pkg} {pid} {uid}\n");
        sync_gameinfo_locked(&mut g, &line);
    }
}

fn sync_gameinfo_locked(state: &mut TrackedState, content: &str) {
    if state.last_written == content {
        return;
    }
    let tmp = format!("{GAMEINFO_PATH}.tmp");
    if fs::write(&tmp, content).is_ok() && fs::rename(&tmp, GAMEINFO_PATH).is_ok() {
        state.last_written = content.to_string();
    } else if fs::write(GAMEINFO_PATH, content).is_ok() {
        state.last_written = content.to_string();
    }
}

// ---------------- /proc helpers ----------------

fn base_pkg(name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() || name.contains('/') {
        return None;
    }
    let base = name.split(':').next().unwrap_or(name);
    if !base.contains('.') || base.starts_with('.') || base.ends_with("_zygote") {
        return None;
    }
    Some(base.to_string())
}

fn process_name(pid: i32) -> Option<String> {
    let raw = fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    let first = raw.split(|&b| b == 0).next()?;
    if first.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(first).into_owned())
}

fn pkg_of_pid_proc(pid: i32) -> Option<String> {
    base_pkg(&process_name(pid)?)
}

fn adj_of(pid: i32) -> i32 {
    fs::read_to_string(format!("/proc/{pid}/oom_score_adj"))
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(999)
}

struct AppProc {
    pid: i32,
    pkg: String,
    uid: i32,
    adj: i32,
}

fn scan_running_apps() -> Vec<AppProc> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir("/proc") else {
        return out;
    };
    for e in rd.flatten() {
        let Ok(pid) = e.file_name().to_string_lossy().parse::<i32>() else {
            continue;
        };
        let Ok(md) = e.metadata() else { continue };
        let uid = md.uid() as i32;
        if !is_app_uid(uid) {
            continue;
        }
        let Some(name) = process_name(pid) else {
            continue;
        };
        let Some(pkg) = base_pkg(&name) else {
            continue;
        };
        out.push(AppProc {
            pid,
            pkg,
            uid,
            adj: adj_of(pid),
        });
    }
    out
}

fn seed_from_proc() {
    let apps = scan_running_apps();
    let mut top: Option<(String, i32, i32)> = None;
    {
        let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
        for a in &apps {
            g.procs.insert(a.pid, (a.pkg.clone(), a.uid));
            if a.adj == 0 && top.is_none() {
                top = Some((a.pkg.clone(), a.pid, a.uid));
            }
        }
    }
    if let Some((pkg, pid, uid)) = top {
        on_foreground_app(&pkg, pid, uid);
    }
}

// ---------------- IPackageManager.getNameForUid ----------------

fn pkg_of_uid(uid: i32) -> Option<String> {
    if let Some(p) = UID_CACHE.lock().unwrap_or_else(|e| e.into_inner()).get(&uid) {
        return Some(p.clone());
    }
    let pm = *PM_BINDER.get()? as P;
    let code = codes()?.pm_name_for_uid;
    if pm.is_null() || code == 0 {
        return None;
    }
    let n = binder::ndk()?;
    let o = binder::call(pm, code, |i| unsafe {
        (n.AParcel_writeInt32)(i, uid);
    })?;
    let mut buf: Vec<u8> = Vec::new();
    let r = unsafe { (n.AParcel_readString)(o, &mut buf as *mut Vec<u8> as P, binder::str_alloc) };
    unsafe { (n.AParcel_delete)(o) };
    if r != 0 {
        return None;
    }
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    let name = String::from_utf8_lossy(&buf[..end]).into_owned();
    let pkg = base_pkg(&name)?;
    let mut g = UID_CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if g.len() >= MAX_UID_CACHE {
        g.clear();
    }
    g.insert(uid, pkg.clone());
    Some(pkg)
}

// ---------------- IProcessObserver callbacks ----------------

fn parcel_string(buf: &[u8]) -> String {
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..end]).into_owned()
}

unsafe extern "C" fn on_observer(_b: P, code: u32, inp: P, _o: P) -> i32 {
    let (Some(n), Some(c)) = (binder::ndk(), codes()) else {
        return 0;
    };
    let (mut pid, mut uid) = (-1i32, -1i32);
    unsafe {
        if code == c.fg_activities {
            let mut fg = false;
            (n.AParcel_readInt32)(inp, &mut pid);
            (n.AParcel_readInt32)(inp, &mut uid);
            (n.AParcel_readBool)(inp, &mut fg);
            if fg {
                send_event(Event::Foreground { pid, uid });
            }
            return 0;
        }
        if c.proc_started != 0 && code == c.proc_started {
            let mut proc_uid = -1i32;
            let mut pkg_uid = -1i32;
            let mut pkg_buf: Vec<u8> = Vec::new();
            let mut proc_buf: Vec<u8> = Vec::new();
            (n.AParcel_readInt32)(inp, &mut pid);
            (n.AParcel_readInt32)(inp, &mut proc_uid);
            (n.AParcel_readInt32)(inp, &mut pkg_uid);
            (n.AParcel_readString)(inp, &mut pkg_buf as *mut Vec<u8> as P, binder::str_alloc);
            (n.AParcel_readString)(inp, &mut proc_buf as *mut Vec<u8> as P, binder::str_alloc);
            let pkg = base_pkg(&parcel_string(&pkg_buf))
                .or_else(|| base_pkg(&parcel_string(&proc_buf)))
                .unwrap_or_default();
            let real_uid = if is_app_uid(pkg_uid) { pkg_uid } else { proc_uid };
            send_event(Event::Started {
                pid,
                uid: real_uid,
                pkg,
            });
            return 0;
        }
        if code == c.proc_died {
            (n.AParcel_readInt32)(inp, &mut pid);
            (n.AParcel_readInt32)(inp, &mut uid);
            send_event(Event::Died { pid });
            return 0;
        }
    }
    0
}

unsafe extern "C" fn on_am_died(_cookie: P) {
    logwarn!("astralopt: ActivityManager binder died (system_server restart), will re-register");
    AM_DIED.store(true, Ordering::SeqCst);
}

fn start_event_worker() {
    let (tx, rx) = mpsc::channel::<Event>();
    if TX.set(tx).is_err() {
        return;
    }
    thread::spawn(move || {
        while let Ok(ev) = rx.recv() {
            match ev {
                Event::Foreground { pid, uid } => {
                    if !is_app_uid(uid) {
                        continue;
                    }
                    let cached = {
                        let g = STATE.lock().unwrap_or_else(|e| e.into_inner());
                        g.procs.get(&pid).map(|(p, _)| p.clone())
                    };
                    let pkg = cached
                        .or_else(|| pkg_of_pid_proc(pid))
                        .or_else(|| pkg_of_uid(uid));
                    if let Some(pkg) = pkg {
                        {
                            let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
                            g.procs.insert(pid, (pkg.clone(), uid));
                        }
                        on_foreground_app(&pkg, pid, uid);
                    }
                }
                Event::Started { pid, uid, pkg } => {
                    if !is_app_uid(uid) {
                        continue;
                    }
                    let pkg = if pkg.is_empty() {
                        match pkg_of_pid_proc(pid).or_else(|| pkg_of_uid(uid)) {
                            Some(p) => p,
                            None => continue,
                        }
                    } else {
                        pkg
                    };
                    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
                    g.procs.insert(pid, (pkg, uid));
                }
                Event::Died { pid } => {
                    let tracked_pkg = {
                        let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
                        g.procs.remove(&pid);
                        g.active.as_ref().map(|a| a.pkg.clone())
                    };
                    if let Some(pkg) = tracked_pkg {
                        if find_pids(&pkg).is_empty() {
                            clear_tracked_if_matches(&pkg);
                        }
                    }
                }
            }
        }
    });
}

fn register_process_observer() -> bool {
    let (Some(n), Some(c)) = (binder::ndk(), codes()) else {
        return false;
    };
    if c.reg_observer == 0 || c.fg_activities == 0 || c.proc_died == 0 {
        return false;
    }
    let am = binder::service(c"activity", c"android.app.IActivityManager");
    if am.is_null() {
        return false;
    }
    let Some(obs_cls) = binder::define_class(c"android.app.IProcessObserver", on_observer) else {
        return false;
    };
    let obs = unsafe { (n.AIBinder_new)(obs_cls, null_mut()) };
    if obs.is_null() {
        return false;
    }
    let death = unsafe { (n.AIBinder_DeathRecipient_new)(on_am_died) };
    if !death.is_null() {
        unsafe { (n.AIBinder_linkToDeath)(am, death, null_mut()) };
    }
    let ok = binder::call(am, c.reg_observer, |i| unsafe {
        (n.AParcel_writeStrongBinder)(i, obs);
    })
    .map(|o| unsafe {
        (n.AParcel_delete)(o);
    })
    .is_some();

    if ok {
        logln!("astralopt: registered native IProcessObserver with ActivityManager");
    } else {
        logwarn!("astralopt: failed to register IProcessObserver");
    }
    ok
}

// ---------------- Focused-task poll (correction + fallback) ----------------

fn start_focused_poller() {
    let Some(c) = codes() else { return };
    if c.focused_task == 0 {
        return;
    }

    thread::spawn(move || {
        let mut task_binder =
            binder::service(c"activity_task", c"android.app.IActivityTaskManager");
        let mut last_scan: Option<Instant> = None;

        loop {
            thread::sleep(Duration::from_millis(FOCUS_POLL_MS));

            if AM_DIED.swap(false, Ordering::SeqCst) {
                let _ = register_process_observer();
                task_binder =
                    binder::service(c"activity_task", c"android.app.IActivityTaskManager");
            }

            if task_binder.is_null() {
                continue;
            }
            let Some(n) = binder::ndk() else { continue };
            let Some(o) = binder::call(task_binder, c.focused_task, |_| {}) else {
                continue;
            };
            let bytes = binder::parcel_words(o);
            unsafe { (n.AParcel_delete)(o) };
            let Some(bytes) = bytes else { continue };

            let candidates = binder::packages_in(&bytes);
            if candidates.is_empty() {
                continue;
            }

            let mut found: Option<(String, i32, i32)> = {
                let g = STATE.lock().unwrap_or_else(|e| e.into_inner());
                candidates.iter().find_map(|cand| {
                    g.procs
                        .iter()
                        .find(|(_, (p, _))| p == cand)
                        .map(|(&pid, (p, uid))| (p.clone(), pid, *uid))
                })
            };

            if found.is_none() {
                let now = Instant::now();
                if last_scan.is_none_or(|t| now.duration_since(t) >= Duration::from_secs(PROC_SCAN_MIN_SEC)) {
                    last_scan = Some(now);
                    let apps = scan_running_apps();
                    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
                    for a in &apps {
                        g.procs.insert(a.pid, (a.pkg.clone(), a.uid));
                    }
                    found = candidates.iter().find_map(|cand| {
                        apps.iter()
                            .find(|a| a.pkg == *cand)
                            .map(|a| (a.pkg.clone(), a.pid, a.uid))
                    });
                }
            }

            if let Some((pkg, pid, uid)) = found {
                on_foreground_app(&pkg, pid, uid);
            }
        }
    });
}

// ---------------- Public entrypoint ----------------

/// Starts the native Binder game monitor inside AstralOpt.
/// Returns `true` if binder monitoring is active.
pub fn start(config_dir: &str) -> bool {
    let Some(n) = binder::ndk() else {
        logerr!("astralopt: native monitor disabled (libbinder_ndk unavailable)");
        return false;
    };

    let Some(c) = load_codes(config_dir) else {
        logerr!("astralopt: native monitor disabled (transaction codes unavailable)");
        return false;
    };
    set_codes(c);

    // Start libbinder_ndk thread pool in background so observer callbacks execute
    // concurrently while main() runs the thread-tuning loop.
    unsafe { (n.ABinderProcess_startThreadPool)() };

    let pm = binder::service_try(c"package", c"android.content.pm.IPackageManager", 20);
    if !pm.is_null() {
        let _ = PM_BINDER.set(pm as usize);
    }

    start_event_worker();
    let observer_ok = register_process_observer();
    seed_from_proc();
    start_focused_poller();

    let focus_ok = codes().is_some_and(|c| c.focused_task != 0);
    if !observer_ok && !focus_ok {
        logerr!("astralopt: neither IProcessObserver nor focused-task poll is available");
        return false;
    }

    logln!(
        "astralopt: native game monitor started (observer={}, focus_poll={})",
        observer_ok,
        focus_ok
    );
    true
}

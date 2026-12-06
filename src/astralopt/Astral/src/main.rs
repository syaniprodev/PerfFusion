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
// main.rs - AstralOpt: game thread/CPU tuner with built-in native Binder monitor.
//
// Tracks the active game natively via libbinder_ndk (IProcessObserver +
// getFocusedRootTaskInfo) and APK/PackageManager game detection, mirroring
// the active game to /data/adb/.config/AstralOpt/gameinfo for inspection.
// Zero JVM / app_process, zero external crates, fully standalone.
//
// Mechanisms:
//   1. cpuset clustering: /dev/cpuset/AstralOpt/{little,big,prime,all}
//   2. sched_setaffinity() per-tid fallback
//   3. MediaTek FPSGO "hard migrate" boost (best-effort)
//
// Layout:
//   android_ffi.rs   raw C bindings (bionic libc + liblog)
//   binder.rs        libbinder_ndk wrapper via dlopen
//   dex.rs           native VDEX/DEX transaction-code resolver
//   codes.rs         binder transaction-code cache
//   game_detect.rs   native game detection (APK AXML + PackageManager dump)
//   monitor.rs       native Binder active-game monitor
//   log.rs           logger: file + logcat, via android_ffi
//   gameinfo.rs      active-game struct + /proc pid lookup
//   topology.rs      CPU cluster detection (little/big/prime) + affinity masks
//   cpuset.rs        cpuset tier setup
//   classify.rs      thread-name -> cluster rules (supports Unity, Unreal Engine)
//   cache.rs         per-game TID classification cache
//   tune.rs          the per-thread tuning pass
//   fpsgo.rs         MediaTek FPSGO boost
//   lock.rs          single-instance flock
//   module_prop.rs   Magisk module.prop status line
//   util.rs          small fs helpers
//
// Build (arm64, Android NDK target), Rust >= 1.85:
//   cargo ndk -t arm64-v8a build --release
//
// Must run as root. std only, no external crates (liblog is linked from the
// NDK sysroot, not from crates.io).

mod android_ffi;
mod binder;
mod cache;
mod classify;
mod codes;
mod cpuset;
mod dex;
mod fpsgo;
mod game_detect;
mod gameinfo;
mod lock;
mod log;
mod module_prop;
mod monitor;
mod policy;
mod schedctl;
mod topology;
mod tune;
mod util;
mod walt;

use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::android_ffi as ffi;
use crate::cache::TidCache;
use crate::gameinfo::{find_pids, read_gameinfo};
use crate::lock::acquire_lock;
use crate::log::LOG_PATH;
use crate::module_prop::{desc_alive, update_module_description, DESC_STOPPED};
use crate::policy::Policy;
use crate::schedctl::SchedCtl;
use crate::topology::{build_masks, detect_topology};
use crate::tune::tune_game_threads;
use crate::walt::Walt;

// logln! / logerr! are #[macro_export]ed from log.rs, so they already live in
// this (crate root) module's macro namespace -- no import needed.

const CONFIG_DIR: &str = "/data/adb/.config/AstralOpt";

const ACTIVE_POLL_SEC: u64 = 1; // while a game is running
const IDLE_POLL_SEC: u64 = 3; // no game -> poll slower, save battery
const REFRESH_SEC: u64 = 15; // force re-apply (affinity may be reset by ROM/app)

static RUNNING: AtomicBool = AtomicBool::new(true);

extern "C" fn handle_signal(_sig: i32) {
    RUNNING.store(false, Ordering::SeqCst);
}

fn main() {
    if unsafe { ffi::geteuid() } != 0 {
        logerr!("astralopt: must run as root");
        std::process::exit(1);
    }

    // Must exist before daemon() so log + lock files can be created.
    let _ = fs::create_dir_all(CONFIG_DIR);

    // stdio -> /dev/null; we have our own persistent logger.
    if unsafe { ffi::daemon(0, 0) } != 0 {
        logwarn!("astralopt: daemon() failed, continuing in foreground");
    }

    unsafe {
        ffi::signal(ffi::SIGPIPE, ffi::SIG_IGN);
        // `signal()` takes a handler address as a raw pointer-sized value.
        ffi::signal(ffi::SIGTERM, handle_signal as *const () as usize);
        ffi::signal(ffi::SIGINT, handle_signal as *const () as usize);
    }

    // Keep the guard alive for the whole of main().
    let _lock_guard = match acquire_lock() {
        Some(f) => f,
        None => {
            logln!(
                "astralopt: another instance is already running (lock: {}), exiting",
                lock::LOCK_PATH
            );
            std::process::exit(1);
        }
    };

    // AsoulOpt-compatible extensions, all feature-gated via tune.conf and
    // self-detecting so unsupported kernels stay no-op.
    let policy = Policy::load();
    let sched = SchedCtl::init(&policy);
    let walt = Walt::init(&policy);

    update_module_description(&desc_alive(std::process::id()));

    logln!(
        "astralopt: starting up (log file: {}, walt={})",
        LOG_PATH,
        walt.available()
    );

    let topo = match detect_topology() {
        Some(t) => t,
        None => {
            logerr!("astralopt: failed to detect CPU topology, aborting");
            std::process::exit(1);
        }
    };
    logln!(
        "astralopt: little={} big={} prime={} all={} cores",
        topo.little.len(),
        topo.big.len(),
        topo.prime.len(),
        topo.all.len()
    );
    if topo.prime.is_empty() {
        logln!("astralopt: no prime tier detected, prime-classified threads fall back to big");
    }

    let masks = build_masks(&topo);
    let cpuset_ready = cpuset::setup_cpuset(&topo);
    if !cpuset_ready {
        logwarn!("astralopt: cpuset setup failed, using sched_setaffinity fallback");
    }

    let fpsgo_available = fpsgo::available();
    if fpsgo_available {
        logln!("astralopt: MediaTek FPSGO hard-migrate available");
    }

    let native_monitor = monitor::start(CONFIG_DIR);

    let mut cache = TidCache::new();
    let mut last_seen_pkg = String::new();
    let mut had_active_game = false;
    let mut last_refresh = Instant::now();

    while RUNNING.load(Ordering::SeqCst) {
        let mut active = false;

        let current_game = if native_monitor {
            monitor::active_game()
        } else {
            read_gameinfo()
        };

        if let Some(gi) = current_game {
            // Discover every process of the game (main + ":sub" children,
            // sandbox clones). This also covers the case where the pid the
            // monitor wrote is stale but the game is still alive.
            let pids = find_pids(&gi.pkg);
            if !pids.is_empty() {
                active = true;

                let force = last_refresh.elapsed() >= Duration::from_secs(REFRESH_SEC);
                if force {
                    last_refresh = Instant::now();
                }

                let st = tune_game_threads(
                    &gi.pkg,
                    &pids,
                    &mut cache,
                    cpuset_ready,
                    &masks,
                    fpsgo_available,
                    force,
                    &sched,
                    &walt,
                );

                // Log only on game change or real new assignments; periodic
                // refresh re-writes are silent.
                if gi.pkg != last_seen_pkg || (st.written > 0 && !force) {
                    logln!(
                        "astralopt: {} (reported pid={}) -> {} proc(s), {} matched, {} assigned, {} failed",
                        gi.pkg,
                        gi.pid,
                        st.procs,
                        st.matched,
                        st.written,
                        st.failed
                    );
                }
                last_seen_pkg.clone_from(&gi.pkg);
                had_active_game = true;
            }
        }

        if !active && had_active_game {
            logln!("astralopt: no active game (gameinfo empty/stale)");
            last_seen_pkg.clear();
            had_active_game = false;
        }

        let sleep = if active { ACTIVE_POLL_SEC } else { IDLE_POLL_SEC };
        thread::sleep(Duration::from_secs(sleep));
    }

    // Return RT policies and uclamp to their original values.
    sched.restore_all();

    update_module_description(DESC_STOPPED);

    logln!("astralopt: shutting down");
}

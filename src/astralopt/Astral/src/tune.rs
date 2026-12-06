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
// tune.rs - the actual per-thread tuning pass over /proc/<pid>/task.

use crate::cache::TidCache;
use crate::classify::{classify_thread, Cluster, CACHE_SKIP};
use crate::cpuset::{assign_tid_to_cpuset, CPUSET_ROOT};
use crate::fpsgo;
use crate::schedctl::SchedCtl;
use crate::topology::{set_affinity, Masks};
use crate::walt::Walt;
use std::collections::HashSet;
use std::fs;

fn read_thread_comm(pid: i32, tid: i32) -> String {
    match fs::read_to_string(format!("/proc/{}/task/{}/comm", pid, tid)) {
        Ok(s) => s.trim_end_matches('\n').to_string(),
        Err(_) => String::new(),
    }
}

/// Returns true if the thread was actually moved/pinned or re-scheduled.
fn assign_thread(
    tid: i32,
    cluster: Cluster,
    cpuset_ready: bool,
    masks: &Masks,
    sched: &SchedCtl,
    walt: &Walt,
) -> bool {
    if cluster == Cluster::Skip {
        return false;
    }

    let moved = if cpuset_ready && assign_tid_to_cpuset(tid, cluster).is_ok() {
        true
    } else {
        // fallback (cpuset unavailable, or this specific write failed)
        let mask = match cluster {
            Cluster::Little => &masks.little,
            Cluster::Big => &masks.big,
            Cluster::Prime => &masks.prime,
            Cluster::All => &masks.all,
            Cluster::Skip => unreachable!(),
        };
        set_affinity(tid, mask)
    };

    // RT policy + uclamp/schedtune, then WALT. These are independent of the
    // cpuset result: they still apply when cpuset is unavailable.
    let sched_ok = sched.apply(tid, cluster);
    if sched_ok {
        walt.apply(tid);
    }
    moved || sched_ok
}

/// TIDs currently resident in the prime cpuset.
///
/// A thread only ends up there without being classified by us when it
/// inherits its parent's cpuset, so tune_pid uses this set to evict those
/// inherited threads before they occupy the single prime core forever.
fn prime_resident_tids(cpuset_ready: bool) -> HashSet<i32> {
    if !cpuset_ready {
        return HashSet::new();
    }
    fs::read_to_string(format!("{}/prime/tasks", CPUSET_ROOT))
        .map(|s| {
            s.split_whitespace()
                .filter_map(|t| t.parse::<i32>().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Prime is a single core on most SoCs, so only ONE thread per process may
/// own it. Additional prime-classified threads (a Unity game spawning several
/// `UnityMain` threads, for example) are demoted to the big cluster.
///
/// `is_holder` is true for the TID that already owned prime before this cycle;
/// it keeps its slot instead of being demoted to itself.
fn effective_cluster(cluster: Cluster, pid_has_prime: bool, is_holder: bool) -> Cluster {
    if cluster == Cluster::Prime && pid_has_prime && !is_holder {
        Cluster::Big
    } else {
        cluster
    }
}

pub struct TuneStats {
    pub matched: i32,
    pub written: i32,
    pub failed: i32,
    /// How many of the game's processes were scanned this cycle.
    pub procs: i32,
}

/// Tunes every process of the active game.
///
/// Games routinely run several processes under one package (`pkg`,
/// `pkg:render`, `pkg:unityKillProcess`, sandboxed clones, ...). `pids` holds
/// all of them, so their threads get pinned too instead of only the pid the
/// foreground monitor happened to report.
///
/// `force` = ignore cache hits and re-apply everything (periodic refresh).
pub fn tune_game_threads(
    pkg: &str,
    pids: &[i32],
    cache: &mut TidCache,
    cpuset_ready: bool,
    masks: &Masks,
    fpsgo_available: bool,
    force: bool,
    sched: &SchedCtl,
    walt: &Walt,
) -> TuneStats {
    let new_game = cache.begin_cycle(pkg);
    let prime_tids = prime_resident_tids(cpuset_ready);
    let mut st = TuneStats {
        matched: 0,
        written: 0,
        failed: 0,
        procs: pids.len() as i32,
    };

    for &pid in pids {
        let written_before = st.written;
        tune_pid(
            pid, cache, cpuset_ready, masks, force, &prime_tids, &mut st, sched, walt,
        );

        // FPSGO hard-migrate is per-pid; only nudge pids we actually touched.
        if new_game || st.written != written_before || force {
            fpsgo::hard_migrate(pid, fpsgo_available);
        }
    }

    cache.end_scan();
    st
}

fn tune_pid(
    pid: i32,
    cache: &mut TidCache,
    cpuset_ready: bool,
    masks: &Masks,
    force: bool,
    prime_tids: &HashSet<i32>,
    st: &mut TuneStats,
    sched: &SchedCtl,
    walt: &Walt,
) {
    let task_dir = format!("/proc/{}/task", pid);
    let entries = match fs::read_dir(&task_dir) {
        Ok(e) => e,
        Err(_) => {
            // Process exited between enumeration and here; nothing to do.
            return;
        }
    };

    let mut tids: Vec<i32> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let tid: i32 = match name.to_str().and_then(|s| s.parse().ok()) {
            Some(t) if t > 0 => t,
            _ => continue,
        };
        tids.push(tid);
    }

    // Which thread already owns this process' prime slot? The cache byte is
    // the source of truth, so the slot survives across scan cycles even when
    // the thread itself is a cache hit (and therefore not re-assigned).
    let holder = tids
        .iter()
        .copied()
        .find(|&tid| cache.get(tid) == Cluster::Prime.cache_byte());
    let mut pid_has_prime = holder.is_some();

    for tid in tids {
        let cached = if force { 0 } else { cache.get(tid) };
        if cached == CACHE_SKIP {
            // Skipped threads are normally left alone, but one that inherited
            // the prime cpuset from a pinned parent would keep stealing the
            // single prime core. Move it out once.
            if prime_tids.contains(&tid)
                && assign_thread(tid, Cluster::All, cpuset_ready, masks, sched, walt)
            {
                st.written += 1;
            }
            continue;
        }
        // Any non-zero, non-skip cache byte means "already assigned":
        // 1=little, 2=big, 3=all, 5=prime.
        if cached != 0 {
            st.matched += 1;
            continue;
        }

        let comm = read_thread_comm(pid, tid);
        if comm.is_empty() {
            continue;
        }

        let cluster = classify_thread(&comm);
        if cluster == Cluster::Skip {
            if prime_tids.contains(&tid)
                && assign_thread(tid, Cluster::All, cpuset_ready, masks, sched, walt)
            {
                st.written += 1;
            }
            cache.put(tid, CACHE_SKIP);
            continue;
        }

        let cluster = effective_cluster(cluster, pid_has_prime, holder == Some(tid));
        st.matched += 1;
        if assign_thread(tid, cluster, cpuset_ready, masks, sched, walt) {
            if cluster == Cluster::Prime {
                pid_has_prime = true;
            }
            cache.put(tid, cluster.cache_byte());
            st.written += 1;
        } else {
            // not cached -> retried next cycle
            st.failed += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_prime_thread_per_process() {
        // first prime candidate is allowed through
        assert_eq!(effective_cluster(Cluster::Prime, false, false), Cluster::Prime);
        // a second prime-classified thread is demoted to big
        assert_eq!(effective_cluster(Cluster::Prime, true, false), Cluster::Big);
        // the existing holder keeps its slot (this is what force-refresh hits)
        assert_eq!(effective_cluster(Cluster::Prime, true, true), Cluster::Prime);
        // other clusters are never touched
        assert_eq!(effective_cluster(Cluster::Big, true, false), Cluster::Big);
        assert_eq!(effective_cluster(Cluster::All, true, false), Cluster::All);
    }

    #[test]
    fn prime_set_is_empty_when_cpuset_is_unavailable() {
        assert!(prime_resident_tids(false).is_empty());
    }
}

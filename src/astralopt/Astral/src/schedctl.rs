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
// schedctl.rs - RT scheduling + the schedtune-equivalent boost.
//
// Two features from AsoulOpt are ported here, plus their modern replacement:
//
//  1. SCHED_RR | SCHED_RESET_ON_FORK for hot game threads (per-thread only;
//     global kernel RT sysctls are left untouched so boot/idle behavior is
//     unaffected).
//
//  2. A schedtune-like per-thread boost. schedtune was removed from mainline;
//     the supported mechanism is uclamp via sched_setattr(), which is what
//     schedutil / sugov_ext / schedhorizon-style EAS governors actually honour.
//     If uclamp is unavailable but /dev/stune exists, fall back to schedtune
//     cgroups. Otherwise this is a silent no-op.
//
// Policy and uclamp are applied in ONE sched_setattr() call: sched_setattr
// always rewrites sched_policy, so doing them separately would reset the RT
// policy we just set. sched_setscheduler() is the fallback for old kernels.

use crate::android_ffi as ffi;
use crate::classify::Cluster;
use crate::logln;
use crate::policy::{Policy, RtScope};
use std::collections::HashSet;
use std::ffi::c_void;
use std::fs;
use std::sync::Mutex;

const UCLAMP_PROBE: &str = "/proc/sys/kernel/sched_util_clamp_min";
const STUNE_ROOT: &str = "/dev/stune";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BoostBackend {
    Uclamp,
    Schedtune,
    None,
}

pub struct SchedCtl {
    rt_enable: bool,
    rt_scope: RtScope,
    rt_priority: i32,
    boost: BoostBackend,
    /// Indexed by cluster_idx(): little, big, prime, all.
    uclamp: [u32; 4],
    stune_boost: [u32; 4],
    /// TIDs whose policy/uclamp we changed, so shutdown can undo it.
    touched: Mutex<HashSet<i32>>,
}

fn cluster_idx(c: Cluster) -> usize {
    match c {
        Cluster::Little => 0,
        Cluster::Big => 1,
        Cluster::Prime => 2,
        Cluster::All => 3,
        Cluster::Skip => 0,
    }
}

fn write_value(path: &str, value: &str) -> bool {
    fs::write(path, format!("{value}\n")).is_ok()
}

impl SchedCtl {
    pub fn init(policy: &Policy) -> Self {
        let mut me = Self {
            rt_enable: policy.rt_enable,
            rt_scope: policy.rt_scope,
            rt_priority: policy.rt_priority,
            boost: BoostBackend::None,
            uclamp: [
                policy.uclamp_all_min, // little
                policy.uclamp_big_min,
                policy.uclamp_prime_min,
                policy.uclamp_all_min,
            ],
            stune_boost: [0, policy.stune_big_boost, policy.stune_prime_boost, 0],
            touched: Mutex::new(HashSet::new()),
        };

        if policy.boost_enable {
            me.boost = if Self::uclamp_works() {
                BoostBackend::Uclamp
            } else if std::path::Path::new(STUNE_ROOT).is_dir() {
                BoostBackend::Schedtune
            } else {
                BoostBackend::None
            };
        }

        logln!(
            "astralopt: schedctl rt={} scope={:?} prio={} boost={:?} uclamp(p/b)={}/{}",
            me.rt_enable,
            me.rt_scope,
            me.rt_priority,
            me.boost,
            me.uclamp[2],
            me.uclamp[1]
        );
        me
    }

    /// Probe sched_setattr on ourselves with a no-op uclamp request.
    fn uclamp_works() -> bool {
        if !std::path::Path::new(UCLAMP_PROBE).exists() {
            return false;
        }
        let attr = ffi::SchedAttr {
            size: std::mem::size_of::<ffi::SchedAttr>() as u32,
            sched_policy: ffi::SCHED_OTHER as u32,
            sched_flags: ffi::SCHED_FLAG_UTIL_CLAMP_MIN | ffi::SCHED_FLAG_UTIL_CLAMP_MAX,
            sched_nice: 0,
            sched_priority: 0,
            sched_runtime: 0,
            sched_deadline: 0,
            sched_period: 0,
            sched_util_min: 0,
            sched_util_max: ffi::UCLAMP_MAX,
        };
        Self::setattr(std::process::id() as i32, &attr)
    }

    fn setattr(tid: i32, attr: &ffi::SchedAttr) -> bool {
        let ptr = attr as *const ffi::SchedAttr as *const c_void;
        unsafe { ffi::syscall(ffi::NR_SCHED_SETATTR, tid as i64, ptr, 0i64) == 0 }
    }

    fn wants_rt(&self, cluster: Cluster) -> bool {
        if !self.rt_enable {
            return false;
        }
        match self.rt_scope {
            RtScope::None => false,
            RtScope::Prime => cluster == Cluster::Prime,
            RtScope::PrimeBig => matches!(cluster, Cluster::Prime | Cluster::Big),
        }
    }

    /// Apply policy + boost to one thread. Returns true if anything changed.
    pub fn apply(&self, tid: i32, cluster: Cluster) -> bool {
        if cluster == Cluster::Skip {
            return false;
        }
        let want_rt = self.wants_rt(cluster);
        let mut ok = false;

        if self.boost == BoostBackend::Uclamp {
            let mut attr = ffi::SchedAttr {
                size: std::mem::size_of::<ffi::SchedAttr>() as u32,
                sched_policy: ffi::SCHED_OTHER as u32,
                sched_flags: ffi::SCHED_FLAG_UTIL_CLAMP_MIN | ffi::SCHED_FLAG_UTIL_CLAMP_MAX,
                sched_nice: 0,
                sched_priority: 0,
                sched_runtime: 0,
                sched_deadline: 0,
                sched_period: 0,
                sched_util_min: self.uclamp[cluster_idx(cluster)],
                sched_util_max: ffi::UCLAMP_MAX,
            };
            if want_rt {
                attr.sched_policy = ffi::SCHED_RR as u32;
                attr.sched_priority = self.rt_priority as u32;
                attr.sched_flags |= ffi::SCHED_FLAG_RESET_ON_FORK;
            }
            ok = Self::setattr(tid, &attr);
        }

        // Fallback for kernels without sched_setattr(), and the policy-only
        // path when the schedtune backend is selected.
        if !ok {
            let (policy, prio) = if want_rt {
                (ffi::SCHED_RR | ffi::SCHED_RESET_ON_FORK, self.rt_priority)
            } else {
                (ffi::SCHED_OTHER, 0)
            };
            let param = ffi::SchedParam { sched_priority: prio };
            ok = unsafe { ffi::sched_setscheduler(tid, policy, &param) == 0 };
        }

        if self.boost == BoostBackend::Schedtune {
            ok = self.stune_apply(tid, cluster) || ok;
        }

        if ok {
            if let Ok(mut set) = self.touched.lock() {
                set.insert(tid);
            }
        }
        ok
    }

    fn stune_apply(&self, tid: i32, cluster: Cluster) -> bool {
        let group = match cluster {
            Cluster::Prime => "top-app",
            Cluster::Big => "foreground",
            _ => "background",
        };
        let tasks = format!("{STUNE_ROOT}/{group}/tasks");
        if fs::write(&tasks, tid.to_string()).is_err() {
            return false;
        }
        if cluster == Cluster::Prime || cluster == Cluster::Big {
            let boost = format!("{STUNE_ROOT}/{group}/schedtune.boost");
            let _ = write_value(&boost, &self.stune_boost[cluster_idx(cluster)].to_string());
        }
        true
    }

    /// Put one thread back to SCHED_OTHER with no clamp.
    pub fn release(&self, tid: i32) {
        let attr = ffi::SchedAttr {
            size: std::mem::size_of::<ffi::SchedAttr>() as u32,
            sched_policy: ffi::SCHED_OTHER as u32,
            sched_flags: ffi::SCHED_FLAG_UTIL_CLAMP_MIN | ffi::SCHED_FLAG_UTIL_CLAMP_MAX,
            sched_nice: 0,
            sched_priority: 0,
            sched_runtime: 0,
            sched_deadline: 0,
            sched_period: 0,
            sched_util_min: 0,
            sched_util_max: ffi::UCLAMP_MAX,
        };
        if !Self::setattr(tid, &attr) {
            let param = ffi::SchedParam { sched_priority: 0 };
            unsafe {
                ffi::sched_setscheduler(tid, ffi::SCHED_OTHER, &param);
            }
        }
        if let Ok(mut set) = self.touched.lock() {
            set.remove(&tid);
        }
    }

    /// Restore every touched thread. Called on shutdown.
    pub fn restore_all(&self) {
        let tids: Vec<i32> = self
            .touched
            .lock()
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default();
        let count = tids.len();
        for tid in tids {
            self.release(tid);
        }
        if count > 0 {
            logln!("astralopt: schedctl: {} thread(s) restored", count);
        }
    }
}

impl Drop for SchedCtl {
    fn drop(&mut self) {
        self.restore_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctl(scope: RtScope, enable: bool) -> SchedCtl {
        SchedCtl {
            rt_enable: enable,
            rt_scope: scope,
            rt_priority: 1,
            boost: BoostBackend::None,
            uclamp: [0; 4],
            stune_boost: [0; 4],
            touched: Mutex::new(HashSet::new()),
        }
    }

    #[test]
    fn prime_scope_only_selects_prime() {
        let c = ctl(RtScope::Prime, true);
        assert!(c.wants_rt(Cluster::Prime));
        assert!(!c.wants_rt(Cluster::Big));
        assert!(!c.wants_rt(Cluster::Little));
        assert!(!c.wants_rt(Cluster::All));
    }

    #[test]
    fn prime_big_scope_and_disable() {
        let c = ctl(RtScope::PrimeBig, true);
        assert!(c.wants_rt(Cluster::Prime));
        assert!(c.wants_rt(Cluster::Big));
        assert!(!c.wants_rt(Cluster::All));

        let off = ctl(RtScope::PrimeBig, false);
        assert!(!off.wants_rt(Cluster::Prime));
    }

    #[test]
    fn skip_is_never_tuned() {
        let c = ctl(RtScope::Prime, true);
        assert!(!c.apply(-1, Cluster::Skip));
    }
}

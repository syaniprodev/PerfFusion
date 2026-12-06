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
// walt.rs - WALT sysctls, ported from AsoulOpt.
//
// WALT nodes only exist on Qualcomm-derived kernels. AstralOpt detects them
// at startup and silently no-ops elsewhere (e.g. MediaTek MT6893, where none
// of these nodes exist). Formats are the exact ones used by AsoulOpt:
//
//   /proc/sys/walt/task_reduce_affinity  -> "<tid> 0"
//   /proc/sys/walt/sched_per_task_boost  -> "<tid> 1"   (best effort)
//   /proc/sys/walt/sched_pipeline_special-> "0"
//
// No global state is changed at init, so there is nothing to restore.

use crate::policy::Policy;
use crate::logln;
use std::fs;

const REDUCE: &str = "/proc/sys/walt/task_reduce_affinity";
const BOOST: &str = "/proc/sys/walt/sched_per_task_boost";
const PIPELINE: &str = "/proc/sys/walt/sched_pipeline_special";

pub struct Walt {
    enabled: bool,
    reduce: bool,
    boost: bool,
    pipeline: bool,
}

impl Walt {
    pub fn init(policy: &Policy) -> Self {
        let me = Self {
            enabled: policy.walt_enable,
            reduce: std::path::Path::new(REDUCE).exists(),
            boost: std::path::Path::new(BOOST).exists(),
            pipeline: std::path::Path::new(PIPELINE).exists(),
        };
        if me.enabled && (me.reduce || me.boost || me.pipeline) {
            logln!(
                "astralopt: WALT detected (reduce={} boost={} pipeline={})",
                me.reduce,
                me.boost,
                me.pipeline
            );
        }
        me
    }

    pub fn available(&self) -> bool {
        self.enabled && (self.reduce || self.boost || self.pipeline)
    }

    /// Called per matched thread. Best-effort: a missing/read-only node is
    /// simply skipped, every call stays independent of the others.
    pub fn apply(&self, tid: i32) {
        if !self.enabled {
            return;
        }
        if self.reduce {
            let _ = fs::write(REDUCE, format!("{tid} 0\n"));
        }
        if self.boost {
            let _ = fs::write(BOOST, format!("{tid} 1\n"));
        }
        if self.pipeline {
            let _ = fs::write(PIPELINE, "0\n");
        }
    }
}

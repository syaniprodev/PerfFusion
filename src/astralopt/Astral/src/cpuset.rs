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
// cpuset.rs - cpuset tiers: /dev/cpuset/AstralOpt/{little,big,prime,all}.

use crate::classify::Cluster;
use crate::topology::{core_list_to_csv, prime_or_big, CpuTopology};
use crate::util::{mkdir_p, write_file};
use crate::logwarn;
use std::fs;
use std::io;

pub const CPUSET_ROOT: &str = "/dev/cpuset/AstralOpt";
const CPUSET_TOP: &str = "/dev/cpuset";

/// Android mounts cpuset with "noprefix" (cpus/mems); stock cgroup v1 uses
/// "cpuset.cpus"/"cpuset.mems". Try both.
fn write_cpuset_attr(dir: &str, name: &str, content: &str) -> io::Result<()> {
    write_file(&format!("{}/{}", dir, name), content)
        .or_else(|_| write_file(&format!("{}/cpuset.{}", dir, name), content))
}

fn read_root_mems() -> String {
    for p in [
        format!("{}/mems", CPUSET_TOP),
        format!("{}/cpuset.mems", CPUSET_TOP),
    ] {
        if let Ok(s) = fs::read_to_string(&p) {
            let s = s.trim();
            if !s.is_empty() {
                return s.to_string();
            }
        }
    }
    "0".to_string()
}

fn setup_cpuset_tier(name: &str, cores: &[i32], mems: &str) -> io::Result<()> {
    let dir = format!("{}/{}", CPUSET_ROOT, name);
    mkdir_p(&dir)?;
    // mems first: a cpuset can't accept tasks until both cpus and mems are set
    let _ = write_cpuset_attr(&dir, "mems", mems);
    write_cpuset_attr(&dir, "cpus", &core_list_to_csv(cores))
}

pub fn setup_cpuset(topo: &CpuTopology) -> bool {
    if mkdir_p(CPUSET_ROOT).is_err() {
        return false;
    }
    // Parent must have cpus/mems before children can get any.
    let mems = read_root_mems();
    let _ = write_cpuset_attr(CPUSET_ROOT, "mems", &mems);
    if write_cpuset_attr(CPUSET_ROOT, "cpus", &core_list_to_csv(&topo.all)).is_err() {
        return false;
    }

    let ok_little = setup_cpuset_tier("little", &topo.little, &mems).is_ok();
    let ok_big = setup_cpuset_tier("big", &topo.big, &mems).is_ok();
    let ok_prime = setup_cpuset_tier("prime", prime_or_big(topo), &mems).is_ok();
    let ok_all = setup_cpuset_tier("all", &topo.all, &mems).is_ok();
    if !(ok_little && ok_big && ok_prime && ok_all) {
        logwarn!(
            "astralopt: cpuset tiers incomplete (little={} big={} prime={} all={})",
            ok_little,
            ok_big,
            ok_prime,
            ok_all
        );
    }
    ok_little && ok_big && ok_prime && ok_all
}

pub fn assign_tid_to_cpuset(tid: i32, cluster: Cluster) -> io::Result<()> {
    let tier = match cluster {
        Cluster::Little => "little",
        Cluster::Big => "big",
        Cluster::Prime => "prime",
        Cluster::All => "all",
        Cluster::Skip => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "skip cluster"))
        }
    };
    write_file(&format!("{}/{}/tasks", CPUSET_ROOT, tier), &tid.to_string())
}

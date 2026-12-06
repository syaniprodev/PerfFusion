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
// topology.rs - CPU cluster detection and sched_setaffinity masks.

use crate::android_ffi as ffi;
use std::fs;

pub const MAX_CPUS: i32 = 32;
/// 1024 bits, same as glibc/bionic cpu_set_t.
pub const MASK_WORDS: usize = 16;

pub struct CpuTopology {
    pub little: Vec<i32>,
    pub big: Vec<i32>,
    pub prime: Vec<i32>,
    pub all: Vec<i32>,
}

/// Parses the highest CPU id out of "0-7" / "0-3,5-7" / "0".
fn parse_max_cpu(s: &str) -> Option<i32> {
    let last = s.trim().rsplit(',').next()?;
    last.rsplit('-').next()?.trim().parse().ok()
}

/// Uses /sys/devices/system/cpu/possible so offline (hotplugged) cores
/// are still part of "all". Cores whose cpufreq dir is missing are left
/// out of little/big/prime (unknown freq) instead of truncating the scan.
///
/// Tiers are derived from the distinct cpuinfo_max_freq values: 3 distinct
/// freqs -> little/big/prime, 2 -> little/big (prime empty), 1 -> split the
/// known cores in half (single-cluster SoC).
pub fn detect_topology() -> Option<CpuTopology> {
    let ncpu = fs::read_to_string("/sys/devices/system/cpu/possible")
        .ok()
        .and_then(|s| parse_max_cpu(&s))
        .map(|m| (m + 1).min(MAX_CPUS))
        .unwrap_or(MAX_CPUS);

    let mut known: Vec<(i32, i64)> = Vec::new();
    for i in 0..ncpu {
        let path = format!("/sys/devices/system/cpu/cpu{}/cpufreq/cpuinfo_max_freq", i);
        if let Ok(c) = fs::read_to_string(&path) {
            if let Ok(v) = c.trim().parse::<i64>() {
                if v > 0 {
                    known.push((i, v));
                }
            }
        }
    }
    if known.is_empty() {
        return None;
    }

    let all: Vec<i32> = (0..ncpu).collect();
    let (little, big, prime) = classify_clusters(&known);

    Some(CpuTopology { little, big, prime, all })
}

/// Splits `(cpu_id, cpuinfo_max_freq)` pairs into (little, big, prime) tiers.
///
/// Distinct freqs, highest first, decide the tier count:
///   3+ -> little / big / prime  (prime = highest freq, e.g. Cortex-X / Oryon)
///   2  -> little / big          (prime empty; caller falls back to big)
///   1  -> split the known cores in half (single-cluster SoC)
fn classify_clusters(known: &[(i32, i64)]) -> (Vec<i32>, Vec<i32>, Vec<i32>) {
    let mut freqs: Vec<i64> = known.iter().map(|&(_, f)| f).collect();
    freqs.sort_unstable_by(|a, b| b.cmp(a));
    freqs.dedup();
    freqs.truncate(3);

    let mut little: Vec<i32> = Vec::new();
    let mut big: Vec<i32> = Vec::new();
    let mut prime: Vec<i32> = Vec::new();

    if freqs.len() == 3 {
        let p = freqs[0];
        let b = freqs[1];
        let l = freqs[2];
        for &(i, f) in known {
            if f == p {
                prime.push(i);
            } else if f == b {
                big.push(i);
            } else if f == l {
                little.push(i);
            } else if f > b {
                prime.push(i);
            } else if f > l {
                big.push(i);
            } else {
                little.push(i);
            }
        }
    } else if freqs.len() == 2 {
        let high = freqs[0];
        for &(i, f) in known {
            if f == high {
                big.push(i);
            } else {
                little.push(i);
            }
        }
        if little.is_empty() {
            let ids: Vec<i32> = known.iter().map(|&(i, _)| i).collect();
            let half = ids.len() / 2;
            if half > 0 {
                little = ids[..half].to_vec();
                big = ids[half..].to_vec();
            } else {
                little = big.clone();
            }
        }
    } else {
        let ids: Vec<i32> = known.iter().map(|&(i, _)| i).collect();
        let half = ids.len() / 2;
        if half == 0 {
            little = ids.clone();
            big.clear();
        } else {
            little = ids[..half].to_vec();
            big = ids[half..].to_vec();
        }
        if little.is_empty() {
            little = big.clone();
        }
        if big.is_empty() {
            big = little.clone();
        }
    }

    (little, big, prime)
}

pub fn core_list_to_csv(cores: &[i32]) -> String {
    cores
        .iter()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// Prime cores, or the big cluster when the SoC has no separate prime tier
/// (2-tier big.LITTLE). Keeps Prime-classified threads on a valid, non-empty
/// set instead of an empty cpuset / all-zero affinity mask, which would make
/// every assignment fail forever.
pub fn prime_or_big(topo: &CpuTopology) -> &[i32] {
    if topo.prime.is_empty() {
        &topo.big
    } else {
        &topo.prime
    }
}

// ---- affinity masks (sched_setaffinity fallback) ----

pub type CpuMask = [u64; MASK_WORDS];

pub struct Masks {
    pub little: CpuMask,
    pub big: CpuMask,
    pub prime: CpuMask,
    pub all: CpuMask,
}

fn make_mask(cores: &[i32]) -> CpuMask {
    let mut m = [0u64; MASK_WORDS];
    for &c in cores {
        let c = c as usize;
        if c < MASK_WORDS * 64 {
            m[c / 64] |= 1u64 << (c % 64);
        }
    }
    m
}

pub fn build_masks(topo: &CpuTopology) -> Masks {
    Masks {
        little: make_mask(&topo.little),
        big: make_mask(&topo.big),
        prime: make_mask(prime_or_big(topo)),
        all: make_mask(&topo.all),
    }
}

pub fn set_affinity(tid: i32, mask: &CpuMask) -> bool {
    unsafe { ffi::sched_setaffinity(tid, std::mem::size_of::<CpuMask>(), mask.as_ptr()) == 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_tiers_prime_split() {
        // 4x little, 3x big, 2x prime (e.g. 1+3+4 style SoC)
        let known = [
            (0, 1_800_000),
            (1, 1_800_000),
            (2, 1_800_000),
            (3, 1_800_000),
            (4, 2_400_000),
            (5, 2_400_000),
            (6, 2_400_000),
            (7, 3_200_000),
            (8, 3_200_000),
        ];
        let (little, big, prime) = classify_clusters(&known);
        assert_eq!(little, vec![0, 1, 2, 3]);
        assert_eq!(big, vec![4, 5, 6]);
        assert_eq!(prime, vec![7, 8]);
    }

    #[test]
    fn two_tiers_no_prime() {
        // classic big.LITTLE: 4x little, 4x big -> prime empty
        let known = [
            (0, 1_900_000),
            (1, 1_900_000),
            (2, 1_900_000),
            (3, 1_900_000),
            (4, 2_800_000),
            (5, 2_800_000),
            (6, 2_800_000),
            (7, 2_800_000),
        ];
        let (little, big, prime) = classify_clusters(&known);
        assert_eq!(little, vec![0, 1, 2, 3]);
        assert_eq!(big, vec![4, 5, 6, 7]);
        assert!(prime.is_empty());
    }

    #[test]
    fn single_cluster_splits_in_half() {
        let known = [(0, 2_000_000), (1, 2_000_000), (2, 2_000_000), (3, 2_000_000)];
        let (little, big, prime) = classify_clusters(&known);
        assert_eq!(little, vec![0, 1]);
        assert_eq!(big, vec![2, 3]);
        assert!(prime.is_empty());
    }

    #[test]
    fn prime_falls_back_to_big_mask() {
        let topo = CpuTopology {
            little: vec![0, 1],
            big: vec![2, 3],
            prime: vec![],
            all: vec![0, 1, 2, 3],
        };
        assert_eq!(prime_or_big(&topo), &[2, 3]);
        let m = build_masks(&topo);
        // prime mask must equal big mask when no real prime tier exists
        assert_eq!(m.prime, m.big);
        assert_ne!(m.prime, [0u64; MASK_WORDS]);
    }
}

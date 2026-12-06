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
// policy.rs - runtime tunables for the AsoulOpt-compatible extensions.
//
// Config: /data/adb/.config/AstralOpt/tune.conf
// Every key is optional; missing/invalid keys fall back to the defaults below.
//
//   # RT scheduling (per-thread game scheduling only, no global sysctl writes)
//   rt=1
//   rt_scope=prime              # none | prime | prime_big
//   rt_priority=1               # 1..99
//
//   # WALT sysctls (auto-detected; silently skipped on non-WALT kernels)
//   walt=1
//
//   # schedtune-equivalent boost for schedutil/sugov/schedhorizon
//   boost=1
//   uclamp_prime_min=512        # 0..1024, 0 = no boost
//   uclamp_big_min=256
//   uclamp_all_min=0
//   stune_prime_boost=50        # only used when /dev/stune exists
//   stune_big_boost=20

use std::fs;

pub const CONFIG_PATH: &str = "/data/adb/.config/AstralOpt/tune.conf";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RtScope {
    None,
    Prime,
    PrimeBig,
}

#[derive(Debug, Clone)]
pub struct Policy {
    pub rt_enable: bool,
    pub rt_scope: RtScope,
    pub rt_priority: i32,
    pub walt_enable: bool,
    pub boost_enable: bool,
    pub uclamp_prime_min: u32,
    pub uclamp_big_min: u32,
    pub uclamp_all_min: u32,
    pub stune_prime_boost: u32,
    pub stune_big_boost: u32,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            rt_enable: true,
            rt_scope: RtScope::Prime,
            rt_priority: 1,
            walt_enable: true,
            boost_enable: true,
            uclamp_prime_min: 512,
            uclamp_big_min: 256,
            uclamp_all_min: 0,
            stune_prime_boost: 50,
            stune_big_boost: 20,
        }
    }
}

impl Policy {
    pub fn load() -> Self {
        let mut p = Self::default();
        let Ok(text) = fs::read_to_string(CONFIG_PATH) else {
            return p;
        };
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let (k, v) = (k.trim(), v.trim().trim_matches('"'));
            match k {
                "rt" => p.rt_enable = parse_bool(v, p.rt_enable),
                "rt_scope" => {
                    p.rt_scope = match v {
                        "none" | "off" => RtScope::None,
                        "prime_big" | "primebig" => RtScope::PrimeBig,
                        _ => RtScope::Prime,
                    }
                }
                "rt_priority" => {
                    if let Ok(n) = v.parse::<i32>() {
                        p.rt_priority = n.clamp(1, 99);
                    }
                }
                "walt" => p.walt_enable = parse_bool(v, p.walt_enable),
                "boost" => p.boost_enable = parse_bool(v, p.boost_enable),
                "uclamp_prime_min" => {
                    p.uclamp_prime_min = parse_uclamp(v, p.uclamp_prime_min)
                }
                "uclamp_big_min" => p.uclamp_big_min = parse_uclamp(v, p.uclamp_big_min),
                "uclamp_all_min" => p.uclamp_all_min = parse_uclamp(v, p.uclamp_all_min),
                "stune_prime_boost" => {
                    p.stune_prime_boost = parse_pct(v, p.stune_prime_boost)
                }
                "stune_big_boost" => p.stune_big_boost = parse_pct(v, p.stune_big_boost),
                _ => {}
            }
        }
        p
    }
}

fn parse_bool(v: &str, fallback: bool) -> bool {
    match v {
        "1" | "y" | "yes" | "on" | "true" => true,
        "0" | "n" | "no" | "off" | "false" => false,
        _ => fallback,
    }
}

fn parse_uclamp(v: &str, fallback: u32) -> u32 {
    v.parse::<u32>().map(|n| n.min(1024)).unwrap_or(fallback)
}

fn parse_pct(v: &str, fallback: u32) -> u32 {
    v.parse::<u32>().map(|n| n.min(100)).unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_safe() {
        let p = Policy::default();
        assert!(p.rt_enable);
        assert_eq!(p.rt_scope, RtScope::Prime);
        assert!((1..=99).contains(&p.rt_priority));
    }

    #[test]
    fn parse_helpers() {
        assert!(parse_bool("yes", false));
        assert!(!parse_bool("off", true));
        assert_eq!(parse_bool("???", true), true);
        assert_eq!(parse_uclamp("9999", 1), 1024);
        assert_eq!(parse_pct("200", 1), 100);
    }
}

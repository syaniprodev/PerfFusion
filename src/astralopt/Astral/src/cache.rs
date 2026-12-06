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
// cache.rs - per-game TID classification cache.
//
// tid -> (cached byte, generation). Every scan cycle bumps `gen`; entries not
// seen in the cycle (dead threads) are pruned in end_scan(), so reused TIDs
// never get a stale hit. Both "assigned" and "skip" results are cached,
// so steady-state cycles don't re-read /proc/.../comm at all.
//
// A single game can own several pids (main process + "pkg:sub" children), yet
// TIDs are unique system-wide, so one tid-keyed map safely covers all of the
// game's processes. The cycle is keyed by package, not pid: the cache is only
// cleared when the tracked game itself changes.

use std::collections::HashMap;

pub struct TidCache {
    map: HashMap<i32, (u8, u32)>,
    owner: String,
    generation: u32,
}

impl TidCache {
    pub fn new() -> Self {
        TidCache {
            map: HashMap::new(),
            owner: String::new(),
            generation: 0,
        }
    }

    /// Starts a new scan cycle for `key` (the game package). Returns true if
    /// the tracked game changed since the last cycle (cache was cleared).
    pub fn begin_cycle(&mut self, key: &str) -> bool {
        let changed = self.owner != key;
        if changed {
            self.map.clear();
            self.owner.clear();
            self.owner.push_str(key);
        }
        self.generation = self.generation.wrapping_add(1);
        changed
    }

    pub fn get(&mut self, tid: i32) -> u8 {
        let g = self.generation;
        match self.map.get_mut(&tid) {
            Some(e) => {
                e.1 = g;
                e.0
            }
            None => 0,
        }
    }

    pub fn put(&mut self, tid: i32, byte: u8) {
        self.map.insert(tid, (byte, self.generation));
    }

    pub fn end_scan(&mut self) {
        let g = self.generation;
        self.map.retain(|_, v| v.1 == g);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{Cluster, CACHE_SKIP};

    #[test]
    fn same_game_keeps_cache_across_pids() {
        let mut c = TidCache::new();
        // cycle 1: main process tunes tid 100
        assert!(c.begin_cycle("com.game"));
        c.put(100, Cluster::Prime.cache_byte());
        c.end_scan();

        // cycle 2: same game, a *second* process (different tid) is scanned
        // alongside; the first tid's entry must survive (no cache thrash).
        assert!(!c.begin_cycle("com.game"));
        assert_eq!(c.get(100), Cluster::Prime.cache_byte());
        c.put(200, CACHE_SKIP);
        c.end_scan();
        assert_eq!(c.get(100), Cluster::Prime.cache_byte());
        assert_eq!(c.get(200), CACHE_SKIP);
    }

    #[test]
    fn switching_game_clears_cache() {
        let mut c = TidCache::new();
        assert!(c.begin_cycle("com.game.a"));
        c.put(100, Cluster::Big.cache_byte());
        c.end_scan();

        assert!(c.begin_cycle("com.game.b"));
        assert_eq!(c.get(100), 0, "stale entry from previous game must be gone");
    }

    #[test]
    fn dead_thread_is_pruned_on_next_cycle() {
        let mut c = TidCache::new();
        c.begin_cycle("com.game");
        c.put(100, Cluster::Little.cache_byte());
        c.end_scan();

        // tid 100 not seen this cycle -> pruned (so a reused tid can't hit)
        c.begin_cycle("com.game");
        c.end_scan();
        assert_eq!(c.get(100), 0);
    }
}

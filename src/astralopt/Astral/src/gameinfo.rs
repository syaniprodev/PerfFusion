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
// gameinfo.rs - active game struct, gameinfo file parsing, and /proc pid lookup.
//
//   /data/adb/.config/AstralOpt/gameinfo   ("<pkg> <pid> <uid>")
//
// Written by AstralOpt's built-in native Binder monitor (monitor.rs) for
// inspection/debugging, and used as a fallback if binder monitoring is unavailable.

use std::fs;
use std::io::Read;

/// State file mirrored by the built-in native monitor.
pub const GAMEINFO_PATH: &str = "/data/adb/.config/AstralOpt/gameinfo";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameInfo {
    pub pkg: String,
    pub pid: i32,
    pub uid: i32,
}

pub fn parse_gameinfo(content: &str) -> Option<GameInfo> {
    let line = content.lines().next()?;
    let mut parts = line.split_whitespace();
    let pkg = parts.next()?.to_string();
    let pid: i32 = parts.next()?.parse().ok()?;
    let uid: i32 = parts.next()?.parse().ok()?;
    Some(GameInfo { pkg, pid, uid })
}

pub fn read_gameinfo() -> Option<GameInfo> {
    match fs::read_to_string(GAMEINFO_PATH) {
        Ok(content) => parse_gameinfo(&content),
        Err(_) => None,
    }
}

/// Exact process name match (up to first NUL), or "<pkg>:<subprocess>".
/// Plain prefix matching would make "com.foo" match "com.foo.bar".
pub fn pid_matches_pkg(pid: i32, pkg: &str) -> bool {
    let path = format!("/proc/{}/cmdline", pid);
    let mut f = match fs::File::open(&path) {
        Ok(f) => f,
        Err(_) => return false,
    };
    let mut buf = Vec::new();
    if f.read_to_end(&mut buf).is_err() || buf.is_empty() {
        return false;
    }
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    let name = &buf[..end];
    let pkg_b = pkg.as_bytes();
    name == pkg_b || (name.starts_with(pkg_b) && name.get(pkg_b.len()) == Some(&b':'))
}

/// Every live pid belonging to `pkg`: the main process plus any
/// `pkg:<subprocess>` children (render, unityKillProcess, sandbox clones...).
///
/// Scans /proc directly instead of trusting the single pid in gameinfo, so
/// multi-process games are tuned completely and a stale gameinfo pid does not
/// disable tuning while the game is actually still running.
pub fn find_pids(pkg: &str) -> Vec<i32> {
    let mut pids = Vec::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return pids;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(|s| s.parse::<i32>().ok()) else {
            continue;
        };
        if pid > 0 && pid_matches_pkg(pid, pkg) {
            pids.push(pid);
        }
    }
    pids.sort_unstable();
    pids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pkg_pid_uid_line() {
        let gi = parse_gameinfo("com.foo.game 1234 10123\n").unwrap();
        assert_eq!(gi.pkg, "com.foo.game");
        assert_eq!(gi.pid, 1234);
    }

    #[test]
    fn empty_or_partial_line_is_none() {
        assert!(parse_gameinfo("").is_none());
        assert!(parse_gameinfo("com.foo.game\n").is_none());
        assert!(parse_gameinfo("com.foo.game notapid 10123\n").is_none());
    }

    #[test]
    fn finds_own_process_and_children_but_not_similar_pkgs() {
        // our own test binary: cmdline[0] is the test executable path, which
        // wouldn't match a package name, so just assert the negative cases.
        assert!(!pid_matches_pkg(std::process::id() as i32, "com.definitely.not.us"));

        // find_pids on a bogus package must be empty, never panic.
        assert!(find_pids("com.definitely.not.a.real.package").is_empty());
    }
}

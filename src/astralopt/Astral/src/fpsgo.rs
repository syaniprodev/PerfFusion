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
// fpsgo.rs - MediaTek FPSGO "hard migrate" boost (best-effort).

use crate::util::{file_exists, write_file};

const FPSGO_ATTR_PATH: &str = "/sys/kernel/fpsgo/fbt/fbt_attr_by_pid";

/// True on MediaTek kernels that expose the FPSGO fbt interface.
pub fn available() -> bool {
    file_exists(FPSGO_ATTR_PATH)
}

pub fn hard_migrate(pid: i32, available: bool) {
    if !available {
        return;
    }
    let _ = write_file(FPSGO_ATTR_PATH, &format!("boost_affinity s {} 2", pid));
}

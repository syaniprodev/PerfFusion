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
// module_prop.rs - reflects daemon state into module.prop's description= line
// (shown by Magisk / the monitor app).

use crate::logerr;
use crate::util::write_file;
use std::fs;

const MODULE_PROP: &str = "/data/adb/modules/AstralOpt/module.prop";

pub fn update_module_description(desc: &str) {
    let content = match fs::read_to_string(MODULE_PROP) {
        Ok(c) => c,
        Err(e) => {
            logerr!("astralopt: failed to read module.prop: {}", e);
            return;
        }
    };

    let new_line = format!("description={}", desc);
    let mut out = String::with_capacity(content.len() + new_line.len() + 2);
    let mut replaced = false;

    for line in content.lines() {
        if line.starts_with("description=") {
            out.push_str(&new_line);
            replaced = true;
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    if !replaced {
        out.push_str(&new_line);
        out.push('\n');
    }

    // tulis ke temp, lalu rename (atomic)
    let tmp = format!("{}.tmp", MODULE_PROP);
    if let Err(e) = write_file(&tmp, &out).and_then(|_| fs::rename(&tmp, MODULE_PROP)) {
        logerr!("astralopt: failed to write module.prop: {}", e);
        let _ = fs::remove_file(&tmp);
    }
}

pub fn desc_alive(pid: u32) -> String {
    format!("[✅AstralOpt is Alive with PID : {}] Game Threads Optimization", pid)
}

pub const DESC_STOPPED: &str = "[❌AstralOpt is not running]";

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
// android_ffi.rs - raw C bindings (bionic libc + liblog) for AstralOpt.
//
// Every unsafe libc/liblog call the daemon makes is declared here, so the
// rest of the crate stays 100% safe Rust. This file only holds ABI details:
// prototypes, flag values and constants -- no policy.

use std::ffi::{c_char, c_int, c_long, c_void};

// ---------------------------------------------------------------------------
// logging (used by crate::log)
// ---------------------------------------------------------------------------

// open(2) flags -- asm-generic values, identical on aarch64/bionic.
pub const O_WRONLY: i32 = 0o0000_0001;
pub const O_CREAT: i32 = 0o0000_0100;
pub const O_APPEND: i32 = 0o0000_2000;
pub const O_CLOEXEC: i32 = 0o0200_0000;

/// lseek(2) `whence`.
pub const SEEK_END: i32 = 2;

// File mode for log files we create: rw-r--r--.
pub const LOG_FILE_MODE: u32 = 0o644;

// android/log.h: enum android_LogPriority.
pub const ANDROID_LOG_INFO: i32 = 4;
pub const ANDROID_LOG_WARN: i32 = 5;
pub const ANDROID_LOG_ERROR: i32 = 6;

/// POSIX `struct tm` (glibc + bionic ABI).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tm {
    pub tm_sec: c_int,
    pub tm_min: c_int,
    pub tm_hour: c_int,
    pub tm_mday: c_int,
    pub tm_mon: c_int,
    pub tm_year: c_int,
    pub tm_wday: c_int,
    pub tm_yday: c_int,
    pub tm_isdst: c_int,
    pub tm_gmtoff: c_long,
    pub tm_zone: *const c_char,
}

impl Tm {
    pub const fn zeroed() -> Self {
        Self {
            tm_sec: 0,
            tm_min: 0,
            tm_hour: 0,
            tm_mday: 0,
            tm_mon: 0,
            tm_year: 0,
            tm_wday: 0,
            tm_yday: 0,
            tm_isdst: 0,
            tm_gmtoff: 0,
            tm_zone: std::ptr::null(),
        }
    }
}

unsafe extern "C" {
    // `open` is variadic in C so it can take the optional mode_t; keeping it
    // variadic here matches the real prototype on every ABI.
    pub fn open(path: *const c_char, flags: i32, ...) -> i32;
    pub fn write(fd: i32, buf: *const c_void, len: usize) -> isize;
    pub fn close(fd: i32) -> i32;
    pub fn lseek(fd: i32, offset: i64, whence: i32) -> i64;
    pub fn rename(old: *const c_char, new: *const c_char) -> i32;
    pub fn localtime_r(timep: *const c_long, result: *mut Tm) -> *mut Tm;
}

// __android_log_write() lives in NDK's liblog (hence the -llog link).
#[link(name = "log")]
unsafe extern "C" {
    pub fn __android_log_write(prio: i32, tag: *const c_char, text: *const c_char) -> i32;
}

// ---------------------------------------------------------------------------
// misc libc (daemon lifecycle, locking, scheduling)
// ---------------------------------------------------------------------------

pub const SIGINT: i32 = 2;
pub const SIGPIPE: i32 = 13;
pub const SIGTERM: i32 = 15;

/// Special `signal()` handler value: ignore the signal.
pub const SIG_IGN: usize = 1;

/// flock(2) operations.
pub const LOCK_EX: i32 = 2;
pub const LOCK_NB: i32 = 4;

unsafe extern "C" {
    pub fn signal(sig: i32, handler: usize) -> usize;
    pub fn geteuid() -> u32;
    pub fn daemon(nochdir: i32, noclose: i32) -> i32;
    pub fn flock(fd: i32, operation: i32) -> i32;
    pub fn sched_setaffinity(pid: i32, cpusetsize: usize, mask: *const u64) -> i32;
}

// ---------------------------------------------------------------------------
// scheduling policy + utilization clamping
// (AsoulOpt-compatible RT support and the modern replacement for schedtune)
// ---------------------------------------------------------------------------

pub const SCHED_OTHER: i32 = 0;
pub const SCHED_RR: i32 = 2;
/// OR-ed into the policy given to sched_setscheduler() (SCHED_RESET_ON_FORK).
pub const SCHED_RESET_ON_FORK: i32 = 0x4000_0000;

/// sched_setattr() flags from linux/sched.h.
pub const SCHED_FLAG_RESET_ON_FORK: u64 = 0x01;
pub const SCHED_FLAG_UTIL_CLAMP_MIN: u64 = 0x20;
pub const SCHED_FLAG_UTIL_CLAMP_MAX: u64 = 0x40;

/// asm-generic syscall number used by aarch64 (verified on this device).
pub const NR_SCHED_SETATTR: i64 = 274;
pub const UCLAMP_MAX: u32 = 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedParam {
    pub sched_priority: i32,
}

/// struct sched_attr (56 bytes). `sched_util_min/max` are the uclamp fields,
/// i.e. the per-task API that supersedes cgroup-based schedtune and is honoured
/// by schedutil / sugov_ext / schedhorizon-style EAS governors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedAttr {
    pub size: u32,
    pub sched_policy: u32,
    pub sched_flags: u64,
    pub sched_nice: i32,
    pub sched_priority: u32,
    pub sched_runtime: u64,
    pub sched_deadline: u64,
    pub sched_period: u64,
    pub sched_util_min: u32,
    pub sched_util_max: u32,
}

unsafe extern "C" {
    pub fn sched_setscheduler(pid: i32, policy: i32, param: *const SchedParam) -> i32;
    /// Generic syscall entry point; used for sched_setattr(2).
    pub fn syscall(num: i64, ...) -> i64;
}

// ---------------------------------------------------------------------------
// dynamic loading, mmap, pipes, Android system properties
// (used by native binder monitor, VDEX/DEX resolver, and APK AXML parser)
// ---------------------------------------------------------------------------

pub const RTLD_NOW: i32 = 2;
pub const PROT_READ: i32 = 1;
pub const MAP_PRIVATE: i32 = 2;
pub const MAP_FAILED: *mut c_void = !0usize as *mut c_void;

unsafe extern "C" {
    pub fn dlopen(filename: *const c_char, flag: i32) -> *mut c_void;
    pub fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    pub fn mmap(
        addr: *mut c_void,
        length: usize,
        prot: i32,
        flags: i32,
        fd: i32,
        offset: i64,
    ) -> *mut c_void;
    pub fn munmap(addr: *mut c_void, length: usize) -> i32;
    pub fn pipe(fds: *mut i32) -> i32;
}

#[cfg(target_os = "android")]
unsafe extern "C" {
    pub fn __system_property_get(name: *const c_char, value: *mut c_char) -> i32;
}

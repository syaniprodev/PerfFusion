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
// binder.rs - minimal libbinder_ndk wrapper loaded via dlopen/dlsym.
//
// Zero external crates; only uses symbols present since Android 10 (API 29 /
// LIBBINDER_NDK) so it works across Android 10-16+ without ABI issues.

use std::ffi::{c_char, c_void, CStr, CString};
use std::io::Read;
use std::os::fd::FromRawFd;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use crate::android_ffi as ffi;
use crate::{logerr, logln, logwarn};

pub type P = *mut c_void;
pub const UNKNOWN_TRANSACTION: i32 = i32::MIN;

macro_rules! ndk_table {
    ($($name:ident($($a:ty),* $(,)?) $(-> $r:ty)?;)*) => {
        #[allow(non_snake_case)]
        pub struct Ndk {
            $(pub $name: unsafe extern "C" fn($($a),*) $(-> $r)?),*
        }

        fn load_ndk() -> Option<Ndk> {
            unsafe {
                let mut path = "/system/lib64/libbinder_ndk.so";
                let mut h = ffi::dlopen(c"/system/lib64/libbinder_ndk.so".as_ptr(), ffi::RTLD_NOW);
                if h.is_null() {
                    path = "libbinder_ndk.so";
                    h = ffi::dlopen(c"libbinder_ndk.so".as_ptr(), ffi::RTLD_NOW);
                }
                if h.is_null() {
                    logerr!("astralopt: dlopen libbinder_ndk.so failed");
                    return None;
                }

                let names: &[&str] = &[$(stringify!($name)),*];
                let mut missing = Vec::new();
                for nm in names {
                    let c = CString::new(*nm).unwrap();
                    if ffi::dlsym(h, c.as_ptr()).is_null() {
                        missing.push(*nm);
                    }
                }
                if !missing.is_empty() {
                    logerr!("astralopt: missing libbinder_ndk symbols: {missing:?}");
                    return None;
                }
                logln!("astralopt: libbinder_ndk loaded from {path} ({} symbols)", names.len());

                Some(Ndk {
                    $($name: {
                        let p = ffi::dlsym(h, concat!(stringify!($name), "\0").as_ptr() as *const c_char);
                        std::mem::transmute::<*mut c_void, unsafe extern "C" fn($($a),*) $(-> $r)?>(p)
                    }),*
                })
            }
        }
    };
}

// Every symbol here is exported by libbinder_ndk since Android 10 (API 29).
ndk_table! {
    AServiceManager_getService(*const c_char) -> P;
    AIBinder_Class_define(
        *const c_char,
        unsafe extern "C" fn(P) -> P,
        unsafe extern "C" fn(P),
        unsafe extern "C" fn(P, u32, P, P) -> i32,
    ) -> P;
    AIBinder_new(P, P) -> P;
    AIBinder_associateClass(P, P) -> bool;
    AIBinder_prepareTransaction(P, *mut P) -> i32;
    AIBinder_transact(P, u32, *mut P, *mut P, u32) -> i32;
    AIBinder_dump(P, i32, *const *const c_char, u32) -> i32;
    AIBinder_DeathRecipient_new(unsafe extern "C" fn(P)) -> P;
    AIBinder_linkToDeath(P, P, P) -> i32;
    AParcel_delete(P);
    AParcel_writeStrongBinder(P, P) -> i32;
    AParcel_writeInt32(P, i32) -> i32;
    AParcel_readInt32(P, *mut i32) -> i32;
    AParcel_readBool(P, *mut bool) -> i32;
    AParcel_readString(P, P, unsafe extern "C" fn(P, i32, *mut *mut c_char) -> bool) -> i32;
    AParcel_readStatusHeader(P, *mut P) -> i32;
    AStatus_isOk(P) -> bool;
    AStatus_getExceptionCode(P) -> i32;
    AStatus_getMessage(P) -> *const c_char;
    AStatus_delete(P);
    ABinderProcess_startThreadPool();
}

pub fn ndk() -> Option<&'static Ndk> {
    static NDK: OnceLock<Option<Ndk>> = OnceLock::new();
    NDK.get_or_init(load_ndk).as_ref()
}

pub fn call(b: P, code: u32, fill: impl FnOnce(P)) -> Option<P> {
    let n = ndk()?;
    unsafe {
        let (mut inp, mut out): (P, P) = (null_mut(), null_mut());
        let r = (n.AIBinder_prepareTransaction)(b, &mut inp);
        if r != 0 {
            logwarn!("astralopt: prepareTransaction(code={code}) failed: {r}");
            return None;
        }
        fill(inp);
        let r = (n.AIBinder_transact)(b, code, &mut inp, &mut out, 0);
        if r != 0 {
            logwarn!("astralopt: transact(code={code}) failed: {r}");
            if !out.is_null() {
                (n.AParcel_delete)(out);
            }
            return None;
        }
        let mut sp: P = null_mut();
        let hr = (n.AParcel_readStatusHeader)(out, &mut sp);
        let ok = hr == 0 && !sp.is_null() && (n.AStatus_isOk)(sp);
        if !ok {
            let ec = if sp.is_null() { 0 } else { (n.AStatus_getExceptionCode)(sp) };
            let msg_ptr = if sp.is_null() { null() } else { (n.AStatus_getMessage)(sp) };
            let msg = if msg_ptr.is_null() {
                String::new()
            } else {
                format!(" ({})", CStr::from_ptr(msg_ptr).to_string_lossy())
            };
            logwarn!("astralopt: binder reply code={code} not OK (hdr={hr}, exc={ec}){msg}");
        }
        if !sp.is_null() {
            (n.AStatus_delete)(sp);
        }
        if ok {
            Some(out)
        } else {
            (n.AParcel_delete)(out);
            None
        }
    }
}

/// Reads the remaining words of a reply parcel into raw bytes (Android 10+ safe).
pub fn parcel_words(parcel: P) -> Option<Vec<u8>> {
    const MAX_BYTES: usize = 4 * 1024 * 1024;
    let n = ndk()?;
    let mut out = Vec::new();
    loop {
        let mut v = 0i32;
        if unsafe { (n.AParcel_readInt32)(parcel, &mut v) } != 0 {
            break;
        }
        if out.len() + 4 > MAX_BYTES {
            return None;
        }
        out.extend_from_slice(&v.to_le_bytes());
    }
    (!out.is_empty()).then_some(out)
}

unsafe extern "C" fn noop_create(a: P) -> P {
    a
}
unsafe extern "C" fn noop_destroy(_: P) {}
unsafe extern "C" fn noop_tx(_: P, _: u32, _: P, _: P) -> i32 {
    UNKNOWN_TRANSACTION
}

pub fn define_class(desc: &CStr, tx: unsafe extern "C" fn(P, u32, P, P) -> i32) -> Option<P> {
    let n = ndk()?;
    let cl = unsafe { (n.AIBinder_Class_define)(desc.as_ptr(), noop_create, noop_destroy, tx) };
    (!cl.is_null()).then_some(cl)
}

pub fn service_try(name: &CStr, desc: &CStr, tries: u32) -> P {
    let Some(n) = ndk() else {
        return null_mut();
    };
    let Some(cl) = define_class(desc, noop_tx) else {
        return null_mut();
    };
    for attempt in 1..=tries {
        let b = unsafe { (n.AServiceManager_getService)(name.as_ptr()) };
        if !b.is_null() && unsafe { (n.AIBinder_associateClass)(b, cl) } {
            if attempt > 1 {
                logln!("astralopt: service {} acquired (attempt {attempt})", name.to_string_lossy());
            }
            return b;
        }
        if attempt == 1 {
            logwarn!("astralopt: service {} not ready yet, waiting...", name.to_string_lossy());
        }
        thread::sleep(Duration::from_millis(100));
    }
    logwarn!(
        "astralopt: service {} unavailable after {} ms",
        name.to_string_lossy(),
        tries * 100
    );
    null_mut()
}

pub fn service(name: &CStr, desc: &CStr) -> P {
    service_try(name, desc, 50)
}

/// Calls `AIBinder_dump` on a system service and returns its output via an OS
/// pipe (zero shell fork, no pipe-buffer deadlock).
pub fn dump_service(name: &CStr, args: &[&CStr]) -> Option<String> {
    let n = ndk()?;
    let binder = unsafe { (n.AServiceManager_getService)(name.as_ptr()) };
    if binder.is_null() {
        return None;
    }

    let mut fds = [-1i32; 2];
    if unsafe { ffi::pipe(fds.as_mut_ptr()) } != 0 {
        return None;
    }
    let (rfd, wfd) = (fds[0], fds[1]);

    let reader = thread::spawn(move || {
        let mut f = unsafe { std::fs::File::from_raw_fd(rfd) };
        let mut buf = Vec::with_capacity(32 * 1024);
        let _ = f.read_to_end(&mut buf);
        buf
    });

    let ptrs: Vec<*const c_char> = args.iter().map(|s| s.as_ptr()).collect();
    let argv = if ptrs.is_empty() { null() } else { ptrs.as_ptr() };
    let status = unsafe { (n.AIBinder_dump)(binder, wfd, argv, ptrs.len() as u32) };
    unsafe { ffi::close(wfd) };

    let bytes = reader.join().ok()?;
    if status != 0 && bytes.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

pub unsafe extern "C" fn str_alloc(data: P, size: i32, out: *mut *mut c_char) -> bool {
    unsafe {
        if out.is_null() {
            return size <= 0;
        }
        if size <= 0 {
            *out = null_mut();
            return true;
        }
        if data.is_null() {
            *out = null_mut();
            return false;
        }
        let v = &mut *(data as *mut Vec<u8>);
        v.clear();
        v.resize(size as usize, 0);
        *out = v.as_mut_ptr() as *mut c_char;
    }
    true
}

/// Extracts package-like UTF-16LE strings from a raw binder parcel blob.
pub fn packages_in(blob: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < blob.len() {
        if blob[i + 1] != 0 || !is_pkg_char(blob[i]) {
            i += 1;
            continue;
        }
        let start = i;
        let mut j = i;
        while j + 1 < blob.len() && blob[j + 1] == 0 && is_pkg_char(blob[j]) {
            j += 2;
        }
        let text: String = blob[start..j].iter().step_by(2).map(|&c| c as char).collect();
        let pkg = text.split('/').next().unwrap_or_default();
        if is_package(pkg) && !out.iter().any(|p| p == pkg) {
            out.push(pkg.to_string());
        }
        i = j.max(i + 1);
    }
    out
}

fn is_pkg_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-' || c == b'/'
}

fn is_package(s: &str) -> bool {
    if !s.contains('.') || s.len() > 255 {
        return false;
    }
    let mut count = 0;
    for part in s.split('.') {
        if part.is_empty()
            || !part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return false;
        }
        count += 1;
    }
    count >= 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_utf16_package_names_from_parcel() {
        let mut blob = vec![0x01, 0x00, 0x00, 0x00];
        for ch in "com.miHoYo.GenshinImpact/.MainActivity".encode_utf16() {
            blob.extend_from_slice(&ch.to_le_bytes());
        }
        blob.extend_from_slice(&[0x00, 0x00]);
        for ch in "android.intent.action.MAIN".encode_utf16() {
            blob.extend_from_slice(&ch.to_le_bytes());
        }
        blob.extend_from_slice(&[0x00, 0x00]);

        let pkgs = packages_in(&blob);
        assert_eq!(pkgs[0], "com.miHoYo.GenshinImpact");
        assert!(pkgs.contains(&"android.intent.action.MAIN".to_string()));
    }
}

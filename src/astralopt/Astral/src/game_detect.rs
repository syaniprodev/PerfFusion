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
// game_detect.rs - native Android game detection (zero JVM / zero shell fork).
//
// Determines whether a package is a game using the same criteria as
// ApplicationInfo.category == CATEGORY_GAME || (flags & FLAG_IS_GAME) != 0:
//
//   1. Fast path: read `AndroidManifest.xml` directly from `/data/app/.../base.apk`
//      (inflated via `dlopen("libz.so")`) and inspect `<application>` for:
//        - `android:appCategory="game"` (res id 0x01010545, value 0)
//        - `android:isGame="true"`      (res id 0x010103f4, boolean != 0)
//   2. Fallback: if the manifest did not declare it (e.g. Google Play set the
//      category via `PackageManager.setApplicationCategoryHint`), query
//      `AIBinder_dump("package", ["package", pkg])` for `IS_GAME` / `category=0`.
//   3. Results are cached per package in memory so each package is checked once.

use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void, CString};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, OnceLock};

use crate::android_ffi as ffi;
use crate::{binder, logwarn};

const ANDROID_NS: &str = "http://schemas.android.com/apk/res/android";
const ANDROID_IS_GAME_ATTR: u32 = 0x0101_03f4;
const ANDROID_APP_CATEGORY_ATTR: u32 = 0x0101_0545;

const MAX_MANIFEST_BYTES: u64 = 4 * 1024 * 1024;
const MAX_CACHE_ENTRIES: usize = 512;

static GAME_CACHE: LazyLock<Mutex<HashMap<String, bool>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static APK_PATHS: LazyLock<Mutex<HashMap<String, PathBuf>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Returns true if `pkg` is categorized as a game by Android.
pub fn is_game_app(pkg: &str) -> bool {
    if pkg.is_empty() {
        return false;
    }
    if let Some(&cached) = GAME_CACHE.lock().unwrap_or_else(|e| e.into_inner()).get(pkg) {
        return cached;
    }

    let is_game = apk_is_game(pkg).unwrap_or(false) || dumpsys_is_game(pkg);

    let mut cache = GAME_CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if cache.len() >= MAX_CACHE_ENTRIES {
        cache.clear();
    }
    cache.insert(pkg.to_string(), is_game);
    is_game
}

// ---------------- Fallback: AIBinder_dump("package", ["package", pkg]) ----------------

fn dumpsys_is_game(pkg: &str) -> bool {
    let Ok(c_pkg) = CString::new(pkg) else {
        return false;
    };
    let Some(dump) = binder::dump_service(c"package", &[c"package", c_pkg.as_c_str()]) else {
        return false;
    };
    parse_dumpsys_is_game(&dump)
}

/// Parses `dumpsys package <pkg>` text for `IS_GAME` flag or `category=0`.
pub fn parse_dumpsys_is_game(dump: &str) -> bool {
    for line in dump.lines() {
        let trimmed = line.trim();

        // e.g. `flags=[ HAS_CODE ALLOW_BACKUP IS_GAME ]` or `pkgFlags=[ ... IS_GAME ... ]`
        if (trimmed.contains("flags=[") || trimmed.contains("Flags=["))
            && let Some((_, rest)) = trimmed.split_once('[')
            && let Some((inside, _)) = rest.split_once(']')
            && inside.split_whitespace().any(|tok| tok == "IS_GAME")
        {
            return true;
        }

        // e.g. `category=0`, `appCategory=0`, `categoryHint=0`, `category=game`
        for token in trimmed.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
            if let Some((k, v)) = token.split_once('=') {
                if matches!(k, "category" | "appCategory" | "categoryHint")
                    && (v == "0" || v.eq_ignore_ascii_case("game"))
                {
                    return true;
                }
            }
        }
    }
    false
}

// ---------------- Fast path: base.apk -> AndroidManifest.xml (AXML) ----------------

fn apk_is_game(pkg: &str) -> Option<bool> {
    let apk = apk_path(pkg)?;
    let manifest = read_zip_entry(&apk, "AndroidManifest.xml")?;
    Some(axml_is_game(&manifest))
}

fn apk_path(pkg: &str) -> Option<PathBuf> {
    {
        let map = APK_PATHS.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(path) = map.get(pkg) {
            if path.is_file() {
                return Some(path.clone());
            }
        }
    }

    let mut fresh = HashMap::new();
    scan_app_root(Path::new("/data/app"), &mut fresh);
    let found = fresh.get(pkg).cloned();

    let mut map = APK_PATHS.lock().unwrap_or_else(|e| e.into_inner());
    if map.len() + fresh.len() > MAX_CACHE_ENTRIES {
        map.clear();
    }
    map.extend(fresh);
    found
}

/// Scans `/data/app/~~<hash>==/<pkg>-<hash>==/base.apk` and legacy flat layouts.
fn scan_app_root(root: &Path, out: &mut HashMap<String, PathBuf>) {
    let Ok(rd) = root.read_dir() else { return };
    for entry in rd.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        if let Some(pkg) = dir_pkg(&dir) {
            let apk = dir.join("base.apk");
            if apk.is_file() {
                out.insert(pkg, apk);
                continue;
            }
        }
        let Ok(inner) = dir.read_dir() else { continue };
        for entry2 in inner.flatten() {
            let d = entry2.path();
            if !d.is_dir() {
                continue;
            }
            let Some(pkg) = dir_pkg(&d) else { continue };
            let apk = d.join("base.apk");
            if apk.is_file() {
                out.insert(pkg, apk);
            }
        }
    }
}

fn dir_pkg(dir: &Path) -> Option<String> {
    let name = dir.file_name()?.to_str()?;
    let (pkg, _) = name.split_once('-')?;
    (!pkg.is_empty() && pkg.contains('.')).then(|| pkg.to_string())
}

// ---------------- minimal ZIP reader + libz.so raw deflate ----------------

fn u16at(b: &[u8], off: usize) -> Option<u16> {
    let s = b.get(off..off + 2)?;
    Some(u16::from_le_bytes([s[0], s[1]]))
}

fn u32at(b: &[u8], off: usize) -> Option<u32> {
    let s = b.get(off..off + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn read_zip_entry(path: &Path, name: &str) -> Option<Vec<u8>> {
    let mut f = File::open(path).ok()?;
    let size = f.metadata().ok()?.len();
    if size < 22 {
        return None;
    }
    let tail_len = size.min(66_000) as usize;
    f.seek(SeekFrom::Start(size - tail_len as u64)).ok()?;
    let mut tail = vec![0u8; tail_len];
    f.read_exact(&mut tail).ok()?;

    let mut eocd = None;
    let mut i = tail_len.checked_sub(22)?;
    loop {
        if u32at(&tail, i) == Some(0x0605_4b50) {
            eocd = Some(i);
            break;
        }
        if i == 0 {
            break;
        }
        i -= 1;
    }
    let e = eocd?;
    let count = u16at(&tail, e + 10)? as usize;
    let cd_size = u32at(&tail, e + 12)? as usize;
    let cd_off = u32at(&tail, e + 16)? as u64;
    if cd_size > 32 * 1024 * 1024 {
        return None;
    }

    let mut cd = vec![0u8; cd_size];
    f.seek(SeekFrom::Start(cd_off)).ok()?;
    f.read_exact(&mut cd).ok()?;

    let mut off = 0usize;
    for _ in 0..count {
        if u32at(&cd, off)? != 0x0201_4b50 {
            return None;
        }
        let method = u16at(&cd, off + 10)?;
        let comp = u32at(&cd, off + 20)? as u64;
        let uncomp = u32at(&cd, off + 24)? as u64;
        let ename_len = u16at(&cd, off + 28)? as usize;
        let extra_len = u16at(&cd, off + 30)? as usize;
        let comment_len = u16at(&cd, off + 32)? as usize;
        let local = u32at(&cd, off + 42)? as u64;
        let ename = cd.get(off + 46..off + 46 + ename_len)?;
        if ename == name.as_bytes() {
            if comp > MAX_MANIFEST_BYTES || uncomp > MAX_MANIFEST_BYTES || uncomp == 0 {
                return None;
            }
            let mut lh = [0u8; 30];
            f.seek(SeekFrom::Start(local)).ok()?;
            f.read_exact(&mut lh).ok()?;
            if u32at(&lh, 0)? != 0x0403_4b50 {
                return None;
            }
            let lh_name = u16at(&lh, 26)? as u64;
            let lh_extra = u16at(&lh, 28)? as u64;
            f.seek(SeekFrom::Start(local + 30 + lh_name + lh_extra)).ok()?;

            return match method {
                0 => {
                    let mut raw = vec![0u8; uncomp as usize];
                    f.read_exact(&mut raw).ok()?;
                    Some(raw)
                }
                8 => {
                    let mut raw = vec![0u8; comp as usize];
                    f.read_exact(&mut raw).ok()?;
                    inflate_raw(&raw, uncomp as usize)
                }
                _ => None,
            };
        }
        off += 46 + ename_len + extra_len + comment_len;
    }
    None
}

#[repr(C)]
struct ZStream {
    next_in: *const u8,
    avail_in: c_uint,
    total_in: c_ulong,
    next_out: *mut u8,
    avail_out: c_uint,
    total_out: c_ulong,
    msg: *const c_char,
    state: *mut c_void,
    zalloc: *const c_void,
    zfree: *const c_void,
    opaque: *mut c_void,
    data_type: c_int,
    adler: c_ulong,
    reserved: c_ulong,
}

type InflateInit2 = unsafe extern "C" fn(*mut ZStream, c_int, *const c_char, c_int) -> c_int;
type Inflate = unsafe extern "C" fn(*mut ZStream, c_int) -> c_int;
type InflateEnd = unsafe extern "C" fn(*mut ZStream) -> c_int;

struct Zlib {
    init2: InflateInit2,
    inflate: Inflate,
    end: InflateEnd,
    version: *const c_char,
}

unsafe impl Send for Zlib {}
unsafe impl Sync for Zlib {}

fn zlib() -> Option<&'static Zlib> {
    static Z: OnceLock<Option<Zlib>> = OnceLock::new();
    Z.get_or_init(|| unsafe {
        let mut h = ffi::dlopen(c"libz.so".as_ptr(), ffi::RTLD_NOW);
        if h.is_null() {
            h = ffi::dlopen(c"libz.so.1".as_ptr(), ffi::RTLD_NOW);
        }
        if h.is_null() {
            logwarn!("astralopt: libz.so unavailable, falling back to PackageManager dump");
            return None;
        }
        let sym = |n: &std::ffi::CStr| ffi::dlsym(h, n.as_ptr());
        let init2 = sym(c"inflateInit2_");
        let inflate = sym(c"inflate");
        let end = sym(c"inflateEnd");
        let ver = sym(c"zlibVersion");
        if init2.is_null() || inflate.is_null() || end.is_null() || ver.is_null() {
            return None;
        }
        let version: unsafe extern "C" fn() -> *const c_char = std::mem::transmute(ver);
        Some(Zlib {
            init2: std::mem::transmute(init2),
            inflate: std::mem::transmute(inflate),
            end: std::mem::transmute(end),
            version: version(),
        })
    })
    .as_ref()
}

fn inflate_raw(data: &[u8], out_len: usize) -> Option<Vec<u8>> {
    let z = zlib()?;
    if data.len() > c_uint::MAX as usize || out_len > c_uint::MAX as usize {
        return None;
    }
    let mut st: ZStream = unsafe { std::mem::zeroed() };
    let mut out = vec![0u8; out_len.max(1)];
    st.next_in = data.as_ptr();
    st.avail_in = data.len() as c_uint;
    st.next_out = out.as_mut_ptr();
    st.avail_out = out.len() as c_uint;

    let r = unsafe { (z.init2)(&mut st, -15, z.version, std::mem::size_of::<ZStream>() as c_int) };
    if r != 0 {
        return None;
    }
    let r = unsafe { (z.inflate)(&mut st, 4) }; // Z_FINISH
    unsafe { (z.end)(&mut st) };
    if r != 1 {
        return None;
    }
    out.truncate(st.total_out as usize);
    Some(out)
}

// ---------------- Binary AndroidManifest.xml (AXML) parser ----------------

struct Pool<'a> {
    b: &'a [u8],
    offs: usize,
    start: usize,
    count: usize,
    utf8: bool,
}

impl<'a> Pool<'a> {
    fn new(b: &'a [u8], off: usize) -> Option<Self> {
        if u16at(b, off)? != 0x0001 {
            return None;
        }
        let hdr = u16at(b, off + 2)? as usize;
        let count = u32at(b, off + 8)? as usize;
        let flags = u32at(b, off + 16)?;
        let start = off.checked_add(u32at(b, off + 20)? as usize)?;
        let offs = off.checked_add(hdr)?;
        if count > 1 << 20 || offs.checked_add(count * 4)? > b.len() {
            return None;
        }
        Some(Pool {
            b,
            offs,
            start,
            count,
            utf8: flags & 0x100 != 0,
        })
    }

    fn get(&self, i: u32) -> Option<String> {
        let i = i as usize;
        if i >= self.count {
            return None;
        }
        let p = self.start.checked_add(u32at(self.b, self.offs + i * 4)? as usize)?;
        if self.utf8 {
            self.utf8_at(p)
        } else {
            self.utf16_at(p)
        }
    }

    fn utf8_at(&self, p: usize) -> Option<String> {
        let (_, n1) = len8(self.b, p)?;
        let (bytes, n2) = len8(self.b, p + n1)?;
        let s = self.b.get(p + n1 + n2..p + n1 + n2 + bytes)?;
        Some(String::from_utf8_lossy(s).into_owned())
    }

    fn utf16_at(&self, p: usize) -> Option<String> {
        let v = u16at(self.b, p)?;
        let (len, hdr) = if v & 0x8000 != 0 {
            ((((v & 0x7fff) as usize) << 16) | u16at(self.b, p + 2)? as usize, 4)
        } else {
            (v as usize, 2)
        };
        if len > 1 << 20 {
            return None;
        }
        let units = (0..len)
            .map(|i| u16at(self.b, p + hdr + i * 2))
            .collect::<Option<Vec<u16>>>()?;
        Some(String::from_utf16_lossy(&units))
    }
}

fn len8(b: &[u8], p: usize) -> Option<(usize, usize)> {
    let b0 = *b.get(p)?;
    if b0 & 0x80 != 0 {
        Some(((((b0 & 0x7f) as usize) << 8) | *b.get(p + 1)? as usize, 2))
    } else {
        Some((b0 as usize, 1))
    }
}

fn resmap_value(resmap: &[u8], idx: u32) -> Option<u32> {
    let off = (idx as usize).checked_mul(4)?;
    u32at(resmap, off)
}

const CHUNK_STRING_POOL: u16 = 0x0001;
const CHUNK_XML: u16 = 0x0003;
const CHUNK_XML_RESOURCE_MAP: u16 = 0x0180;
const CHUNK_XML_START_ELEMENT: u16 = 0x0102;

/// Checks binary `AndroidManifest.xml` for `<application android:appCategory="game">`
/// or `<application android:isGame="true">`.
pub fn axml_is_game(xml: &[u8]) -> bool {
    if u16at(xml, 0) != Some(CHUNK_XML) {
        return false;
    }
    let Some(mut off) = u16at(xml, 2).map(|v| v as usize) else {
        return false;
    };
    let mut pool: Option<Pool> = None;
    let mut resmap: &[u8] = &[];

    while off + 8 <= xml.len() {
        let Some(ty) = u16at(xml, off) else { break };
        let Some(hdr) = u16at(xml, off + 2).map(|v| v as usize) else { break };
        let Some(size) = u32at(xml, off + 4).map(|v| v as usize) else { break };
        if size < 8 || off.checked_add(size).is_none_or(|end| end > xml.len()) {
            break;
        }
        match ty {
            CHUNK_STRING_POOL if pool.is_none() => {
                pool = Pool::new(xml, off);
            }
            CHUNK_XML_RESOURCE_MAP if hdr <= size => {
                resmap = &xml[off + hdr..off + size];
            }
            CHUNK_XML_START_ELEMENT => {
                if let Some(ref p) = pool {
                    if let Some(found) = check_application_attrs(xml, off, hdr, p, resmap) {
                        return found;
                    }
                }
            }
            _ => {}
        }
        off += size;
    }
    false
}

fn check_application_attrs(
    xml: &[u8],
    off: usize,
    hdr: usize,
    p: &Pool,
    resmap: &[u8],
) -> Option<bool> {
    let ext = off + hdr;
    if p.get(u32at(xml, ext + 4)?).as_deref() != Some("application") {
        return None;
    }
    let attr_start = u16at(xml, ext + 8)? as usize;
    let attr_size = u16at(xml, ext + 10)? as usize;
    let attr_count = u16at(xml, ext + 12)? as usize;
    let base = ext + attr_start;

    for k in 0..attr_count {
        let a = base + k * attr_size;
        if a + 20 > xml.len() {
            break;
        }
        let ns = u32at(xml, a)?;
        let name = u32at(xml, a + 4)?;
        let dtype = *xml.get(a + 15)?;
        let data = u32at(xml, a + 16)?;

        let res_id = resmap_value(resmap, name);
        let is_android_ns = || p.get(ns).as_deref() == Some(ANDROID_NS);

        let is_app_category = res_id == Some(ANDROID_APP_CATEGORY_ATTR)
            || (p.get(name).as_deref() == Some("appCategory") && is_android_ns());
        if is_app_category && matches!(dtype, 0x10 | 0x11) && data == 0 {
            return Some(true);
        }

        let is_game_attr = res_id == Some(ANDROID_IS_GAME_ATTR)
            || (p.get(name).as_deref() == Some("isGame") && is_android_ns());
        if is_game_attr && dtype == 0x12 && data != 0 {
            return Some(true);
        }
    }
    Some(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dumpsys_detects_is_game_flag_and_category_zero() {
        let with_flag = "  pkgFlags=[ HAS_CODE ALLOW_BACKUP IS_GAME ]\n  category=-1\n";
        assert!(parse_dumpsys_is_game(with_flag));

        let with_cat = "  flags=[ HAS_CODE ALLOW_BACKUP ]\n  category=0\n";
        assert!(parse_dumpsys_is_game(with_cat));

        let with_hint = "  User 0: installed=true categoryHint=0\n";
        assert!(parse_dumpsys_is_game(with_hint));

        let non_game = "  flags=[ HAS_CODE ALLOW_BACKUP ]\n  category=-1\n  category=1\n";
        assert!(!parse_dumpsys_is_game(non_game));

        let tricky = "  flags=[ NOT_IS_GAME_FLAG ]\n  category=01\n";
        assert!(!parse_dumpsys_is_game(tricky));
    }
}

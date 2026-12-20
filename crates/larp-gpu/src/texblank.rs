use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

fn list() -> Option<&'static Vec<String>> {
    static LIST: OnceLock<Option<Vec<String>>> = OnceLock::new();
    LIST.get_or_init(|| {
        let exe = std::env::current_exe().ok()?;
        let text = std::fs::read_to_string(exe.with_file_name("texblank.txt")).ok()?;
        Some(text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect())
    })
    .as_ref()
}

pub(crate) fn seen(resource: &[u32; 14], address: u64) {
    if list().is_none() || resource[0] == 1 {
        return;
    }
    let bytes = crate::resource::placed_bytes(resource).unwrap_or(0) as usize;
    let mapped = crate::texture::mapped_bytes(address as *const u8, bytes) >= bytes as u64;
    blank(resource, address, address as *mut u8, if mapped { bytes } else { 0 });
}

pub(crate) fn blank(resource: &[u32; 14], id: u64, at: *mut u8, bytes: usize) {
    let Some(list) = list() else { return };
    let width = u64::from(resource[4]) | u64::from(resource[5]) << 32;
    let key = format!("{}x{}f{}m{}", width, resource[6], resource[8], resource[7] >> 16);
    static SEEN: OnceLock<Mutex<HashSet<u64>>> = OnceLock::new();
    let new = SEEN.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()).insert(id);
    let hashed = bytes > 0 && list.iter().any(|l| l == "#" || l.split('#').next() == Some(key.as_str()));
    let hash = if hashed {
        let data = unsafe { std::slice::from_raw_parts(at, bytes) };
        data.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3))
    } else {
        0
    };
    let tagged = format!("{key}#{hash:016x}");
    if new && list.iter().any(|l| l == "?" || (l == "#" && hashed)) {
        tracing::info!(key, id = format_args!("{id:#x}"), bytes, hash = format_args!("{hash:016x}"), "tex");
    }
    if bytes > 0 && list.iter().any(|l| *l == key || *l == tagged) {
        unsafe { std::ptr::write_bytes(at, 0, bytes) };
        if new {
            tracing::info!(key, id = format_args!("{id:#x}"), bytes, "tex blanked");
        }
    }
}

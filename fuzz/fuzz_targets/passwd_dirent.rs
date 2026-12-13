//! `/etc/passwd` lookups and `getdents64` buffers. An entry built for a uid
//! is found again; directories found are fields of the input; dirent
//! parsing makes progress and keeps names inside their records.
#![no_main]

use libfuzzer_sys::fuzz_target;
use linux_none_rt::dirent::Iter;
use linux_none_rt::passwd::home_dir;

/// `d_ino`, `d_off`, `d_reclen` and `d_type` come before the name.
const NAME: usize = 19;

fn offset_in(outer: &[u8], inner: &[u8]) -> usize {
    let off = inner.as_ptr() as usize - outer.as_ptr() as usize;
    assert!(off + inner.len() <= outer.len());
    off
}

fuzz_target!(|data: &[u8]| {
    let Some((uid, rest)) = data.split_first_chunk::<4>() else {
        return;
    };
    let uid = u32::from_le_bytes(*uid);

    if let Some(dir) = home_dir(rest, uid) {
        offset_in(rest, dir);
        assert!(!dir.contains(&b':') && !dir.contains(&b'\n'));
    }

    // an entry for `uid` ahead of the rest is the one found
    let dir: Vec<u8> = rest
        .iter()
        .copied()
        .filter(|&b| b != b':' && b != b'\n')
        .take(64)
        .collect();
    let mut file = format!("user:x:{uid}:0:gecos:").into_bytes();
    file.extend_from_slice(&dir);
    file.extend_from_slice(b":/bin/sh\n");
    file.extend_from_slice(rest);
    assert_eq!(home_dir(&file, uid), Some(&dir[..]));

    let mut it = Iter::new(rest);
    let mut entries = 0;
    let mut left = it.remaining();
    while let Some(e) = it.next() {
        offset_in(rest, e.name);
        assert!(!e.name.contains(&0));
        // each record is longer than its header
        assert!(it.remaining() + NAME < left);
        left = it.remaining();
        entries += 1;
        assert!(entries <= rest.len() / (NAME + 1));
    }
});

//! The vDSO's ELF parser on arbitrary images: offsets it returns are inside
//! the image.
#![no_main]

use libfuzzer_sys::fuzz_target;
use linux_none_rt::vdso::{image_size, lookup};

/// What the runtime looks up on x86_64 and aarch64.
const SYMBOLS: [(&[u8], &[u8]); 2] = [
    (b"__vdso_clock_gettime", b"LINUX_2.6"),
    (b"__kernel_clock_gettime", b"LINUX_2.6.39"),
];

fuzz_target!(|img: &[u8]| {
    if let Some(n) = image_size(img) {
        // at least the ELF header
        assert!(n >= 64);
    }
    for (name, version) in SYMBOLS {
        if let Some(off) = lookup(img, name, version) {
            assert!(off < img.len());
        }
    }
});

//! Local time from TZif files and POSIX TZ strings, for any time: no
//! panics or overflow, and POSIX offsets stay in the range the syntax
//! allows.
#![no_main]

use libfuzzer_sys::fuzz_target;
use linux_none_rt::tz::{Local, civil_from_days, days_from_civil, posix, tzif};

/// POSIX allows offsets up to 24:59:59 (RFC 8536 relaxes rule times, not
/// offsets); daylight time defaults to an hour ahead of standard time.
const MAX_OFFSET: i32 = 25 * 3600 + 3600;

fn check(l: Local) {
    // NUL-padded, at most 7 bytes
    assert_eq!(l.abbr[7], 0);
}

fuzz_target!(|data: &[u8]| {
    let Some((t, rest)) = data.split_first_chunk::<8>() else {
        return;
    };
    let t = i64::from_le_bytes(*t);
    let Some((&which, input)) = rest.split_first() else {
        return;
    };
    if which & 1 == 0 {
        if let Some(l) = tzif(input, t) {
            check(l);
        }
    } else if let Some(l) = posix(input, t) {
        check(l);
        assert!(
            l.offset.abs() <= MAX_OFFSET,
            "offset {} out of range",
            l.offset
        );
    }
    // the calendar conversion behind both is a bijection
    let days = t.div_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    assert!((1..=12).contains(&m) && (1..=31).contains(&d));
    assert_eq!(days_from_civil(y, m, d), days);
});

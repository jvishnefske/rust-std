//! Reply parsing: `check_reply` and `parse_answers` on arbitrary messages.
//! The addresses found fit the output, are distinct and of the queried
//! family, and parsing is deterministic (a second pass adds nothing).
#![no_main]

use core::net::{IpAddr, Ipv4Addr};

use libfuzzer_sys::fuzz_target;
use linux_none_rt::dns::{TYPE_A, TYPE_AAAA, check_reply, parse_answers, read_name};

fuzz_target!(|data: &[u8]| {
    let Some((&cap, msg)) = data.split_first() else {
        return;
    };
    // the question as the message states it, so check_reply can pass
    let Some(&[hi, lo]) = msg.first_chunk::<2>() else {
        return;
    };
    let id = u16::from_be_bytes([hi, lo]);
    let Some((qname, pos)) = read_name(msg, 12) else {
        return;
    };
    let Some(&[th, tl]) = msg.get(pos..).and_then(<[u8]>::first_chunk::<2>) else {
        return;
    };
    let qtype = u16::from_be_bytes([th, tl]);
    if let Some(reply) = check_reply(msg, id, &qname, qtype) {
        assert!(reply.rcode < 16);
    }

    let cap = (cap as usize % 8) + 1;
    let mut out = [IpAddr::V4(Ipv4Addr::UNSPECIFIED); 8];
    let mut n = 0;
    let first = parse_answers(msg, &qname, qtype, &mut out[..cap], &mut n);
    assert!(n <= cap);
    for (i, ip) in out[..n].iter().enumerate() {
        assert!(!out[..i].contains(ip), "duplicate address");
        match ip {
            IpAddr::V4(_) => assert_eq!(qtype, TYPE_A),
            IpAddr::V6(_) => assert_eq!(qtype, TYPE_AAAA),
        }
    }
    let found = n;
    let second = parse_answers(msg, &qname, qtype, &mut out[..cap], &mut n);
    assert_eq!(first, second);
    assert_eq!(n, found, "a second pass only finds duplicates");
});

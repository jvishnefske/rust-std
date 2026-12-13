//! Domain names: text to wire format and back, a query for any valid name
//! is accepted as its own reply's question, and names read from arbitrary
//! messages (with compression pointers) stay in bounds.
#![no_main]

use libfuzzer_sys::fuzz_target;
use linux_none_rt::dns::{Name, Reply, TYPE_A, TYPE_AAAA, build_query, check_reply, read_name};

/// `dns::MAXQUERY`: header, the longest name, type, class and OPT record.
const MAXQUERY: usize = 12 + 255 + 4 + 11;

/// A name in wire format: at most 255 bytes, labels of 1 to 63 bytes, the
/// final empty label last.
fn check_wire(wire: &[u8]) {
    assert!(wire.len() <= 255);
    let mut pos = 0;
    while wire[pos] != 0 {
        let len = wire[pos] as usize;
        assert!((1..=63).contains(&len));
        pos += 1 + len;
    }
    assert_eq!(pos + 1, wire.len());
}

fuzz_target!(|data: &[u8]| {
    if let Some(name) = Name::from_text(data) {
        let wire = name.as_bytes();
        check_wire(wire);
        let text = data.strip_suffix(b".").unwrap_or(data);
        assert_eq!(wire.len(), text.len() + 2);
        let (back, end) = read_name(wire, 0).expect("a name's own wire format reads back");
        assert_eq!((back.as_bytes(), end), (wire, wire.len()));

        let id = u16::from_le_bytes([data[0], *data.last().unwrap_or(&0)]);
        for (qtype, edns) in [(TYPE_A, false), (TYPE_AAAA, true)] {
            let mut query = [0; MAXQUERY];
            let len = build_query(&mut query, id, &name, qtype, edns);
            let mut reply = query[..len].to_vec();
            reply[2] |= 0x80;
            assert_eq!(
                check_reply(&reply, id, &name, qtype),
                Some(Reply {
                    rcode: 0,
                    truncated: false
                })
            );
            // the query itself (no response bit) is not a reply
            assert_eq!(check_reply(&query[..len], id, &name, qtype), None);
        }
    }

    if let Some((&pos, msg)) = data.split_first()
        && let Some((name, end)) = read_name(msg, pos as usize)
    {
        // the name ends after where it starts, inside the message
        assert!(end > pos as usize && end <= msg.len());
        check_wire(name.as_bytes());
        let (again, _) = read_name(name.as_bytes(), 0).expect("an uncompressed copy reads back");
        assert_eq!(again.as_bytes(), name.as_bytes());
    }
});

//! `resolv.conf` parsing: any text yields a usable configuration within the
//! documented bounds.
#![no_main]

use libfuzzer_sys::fuzz_target;
use linux_none_rt::dns::{Config, MAXNS};

fuzz_target!(|text: &[u8]| {
    let conf = Config::parse(text);
    // without a usable `nameserver` line, 127.0.0.1 is the server
    assert!(conf.nameservers[0].is_some());
    let servers = conf.nameservers.iter().take_while(|s| s.is_some()).count();
    assert!(servers <= MAXNS);
    assert!(
        conf.nameservers[servers..].iter().all(Option::is_none),
        "servers fill the slots in order"
    );
    assert!(conf.ndots <= 15);
    assert!((1000..=30_000).contains(&conf.timeout_ms) && conf.timeout_ms % 1000 == 0);
    assert!((1..=5).contains(&conf.attempts));
    let mut total = 0;
    for domain in conf.search() {
        assert!(!domain.is_empty());
        assert!(!domain.iter().any(u8::is_ascii_whitespace));
        total += domain.len() + 1;
    }
    assert!(total <= 256 + 1);
});

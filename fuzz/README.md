# Fuzzing the runtime's parsers

[cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) (libFuzzer) targets
for the parts of `linux_none_rt` that read untrusted bytes. They build for
the host, like the Kani proofs and `harness/tests/`. This crate has its own
`[workspace]`, so it is not part of the host workspace.

| target | what it feeds | oracle |
| --- | --- | --- |
| `dns_config` | `dns::Config::parse` (`resolv.conf`) | servers, options and search domains stay in their documented bounds |
| `dns_name` | `dns::Name::from_text`, `dns::read_name`, `build_query`/`check_reply` | text → wire → text round trip; a query for any valid name is accepted as its own reply; names read through compression pointers stay in bounds |
| `dns_reply` | `dns::check_reply`, `dns::parse_answers` | addresses fit the output, are distinct and of the queried family; a second pass adds nothing |
| `tz` | `tz::tzif`, `tz::posix` at any time | no overflow; POSIX offsets within ±25 hours; the calendar conversion is a bijection |
| `vdso` | `vdso::image_size`, `vdso::lookup` | offsets returned lie inside the image |
| `passwd_dirent` | `passwd::home_dir`, `dirent::Iter` | an entry built for a uid is found again; dirent parsing always makes progress and keeps names in their records |

`corpus/<target>/` holds the seeds (the zoneinfo files, the qemu vDSO from
`harness/tests/data/`, hand-built DNS messages and `getdents64` buffers).

## Running

The repository's `rust-toolchain.toml` pins the nightly cargo-fuzz needs.

```sh
cargo install cargo-fuzz --locked
cd fuzz
cargo fuzz run tz corpus-work/tz corpus/tz -- -max_total_time=60
```

New inputs go to `corpus-work/` (ignored by git), so the checked-in seeds stay
small. A crash is written to `artifacts/<target>/`; reproduce it with
`cargo fuzz run <target> artifacts/<target>/crash-...`, fix the runtime and add
the input as a test in `harness/tests/`.

## CI

`.github/workflows/fuzz.yml` runs every target for 60 s on each pull request
and push to `main`, and for 10 minutes nightly (or as long as a manual run
asks). The grown corpus is cached between runs; crashes are uploaded as
artifacts.

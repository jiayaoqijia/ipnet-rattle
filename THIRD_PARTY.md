# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `ipnet`

Copyright (c) 2017, Juniper Networks, Inc., as its license file says, under the [MIT](licenses/ipnet/LICENSE-MIT) or
[Apache-2.0](licenses/ipnet/LICENSE-APACHE) license, as you choose. Its source is at
[krisprice/ipnet](https://github.com/krisprice/ipnet).

| Files | Follow |
|:--|:--|
| `ipnet/src` | The interface of version 2.12.3: the names, the signatures, what each function does and the text of each error |
| `ipnet/src/aggregate.rt`, `subnets_v4.rt`, `subnets_v6.rt` | Its method too: sort pairs of addresses, join them, and cut them into networks |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The definition

`ipnet/specs` was written for this port. It copies no text from elsewhere, and uses the text of an address from Rattle's
standard library.

## Networks elsewhere in Rattle

The [README](README.md) names another project that has them. Nothing here comes from it.

## The random numbers of the tests

`tests/vector_test/src/cases.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.

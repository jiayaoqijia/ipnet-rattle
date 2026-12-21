// Copyright 2026 The ipnet-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `ipnet` 2.12.3 gives for each case of `tests/vector_test/src/cases.rs`, one line for
//! each case.

use ipnet::{IpAddrRange, Ipv4AddrRange, Ipv6AddrRange};
use std::io::Write;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

#[path = "../../vector_test/src/cases.rs"]
mod cases;

impl cases::Ends for Ipv4AddrRange {
    type Ip = Ipv4Addr;

    fn least(self) -> Option<Ipv4Addr> {
        Iterator::min(self)
    }

    fn largest(self) -> Option<Ipv4Addr> {
        Iterator::max(self)
    }
}

impl cases::Ends for Ipv6AddrRange {
    type Ip = Ipv6Addr;

    fn least(self) -> Option<Ipv6Addr> {
        Iterator::min(self)
    }

    fn largest(self) -> Option<Ipv6Addr> {
        Iterator::max(self)
    }
}

impl cases::Ends for IpAddrRange {
    type Ip = IpAddr;

    fn least(self) -> Option<IpAddr> {
        Iterator::min(self)
    }

    fn largest(self) -> Option<IpAddr> {
        Iterator::max(self)
    }
}

fn main() {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for number in 0..cases::GROUPS {
        for line in cases::group(number) {
            writeln!(out, "{line}").unwrap();
        }
    }
    out.flush().unwrap();
}

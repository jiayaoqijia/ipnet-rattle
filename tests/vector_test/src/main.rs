// Copyright 2026 The ipnet-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Goes over the cases and compares each line with that of the file named on the command line, which tests/oracle
// wrote.

mod cases;

use ipnet::{IpAddrRange, Ipv4AddrRange, Ipv6AddrRange};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

impl cases::Ends for Ipv4AddrRange {
    type Ip = Ipv4Addr;

    fn least(self) -> Option<Ipv4Addr> {
        self.min()
    }

    fn largest(self) -> Option<Ipv4Addr> {
        self.max()
    }
}

impl cases::Ends for Ipv6AddrRange {
    type Ip = Ipv6Addr;

    fn least(self) -> Option<Ipv6Addr> {
        self.min()
    }

    fn largest(self) -> Option<Ipv6Addr> {
        self.max()
    }
}

impl cases::Ends for IpAddrRange {
    type Ip = IpAddr;

    fn least(self) -> Option<IpAddr> {
        self.min()
    }

    fn largest(self) -> Option<IpAddr> {
        self.max()
    }
}

// The end of the line that starts at `from`.
fn line_end(data: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != b'\n' {
        i += 1;
    }
    i
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    let mut from = 0;
    for number in 0..cases::GROUPS {
        let lines = cases::group(number);
        let mut wrong = 0;
        for line in &lines {
            let end = line_end(&data, from);
            if from < data.len() && line.as_bytes() == &data[from..end] {
                passed += 1;
            } else {
                failed += 1;
                wrong += 1;
                if wrong <= 3 {
                    println!("wrong: {}", line);
                    if from < data.len() {
                        println!("   not: {}", String::from_utf8_lossy(&data[from..end]));
                    }
                }
            }
            from = end + 1;
        }
        println!("{:<28} {:>8} cases, {} wrong", cases::NAMES[number], lines.len(), wrong);
    }
    if from < data.len() {
        println!("the file has more lines than there are cases");
        failed += 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}

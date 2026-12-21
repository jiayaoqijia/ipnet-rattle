// Copyright 2026 The ipnet-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the main functions. This file also compiles against the Rust crate `ipnet`, with which it compares: see
// README.md.

use ipnet::{IpNet, Ipv4Net, Ipv6Net};
use std::hint::black_box;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::str::FromStr;
use std::time::Instant;

// `best` is the time of all rounds together, each with `each` items.
fn report(name: &str, best: u64, rounds: usize, each: usize) {
    let hundredths = best * 100 / (rounds * each) as u64;
    println!("{:<34} {:>7}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

const RUNS: usize = 15;
const COUNT: usize = 1000;

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *state >> 32
}

fn wide(state: &mut u64) -> u128 {
    let mut value = 0;
    for _ in 0..4 {
        value = value << 32 | next(state) as u128;
    }
    value
}

pub fn all() {
    let mut state = 20261221;
    let mut nets_v4: Vec<Ipv4Net> = Vec::new();
    let mut nets_v6: Vec<Ipv6Net> = Vec::new();
    let mut texts: Vec<String> = Vec::new();
    let mut texts_v6: Vec<String> = Vec::new();
    // For `aggregate`, networks that lie near to each other.
    let mut near: Vec<Ipv4Net> = Vec::new();
    let mut near_v6: Vec<Ipv6Net> = Vec::new();
    for _ in 0..COUNT {
        let prefix_len = (next(&mut state) % 33) as u8;
        let net = Ipv4Net::new(Ipv4Addr::from_bits(next(&mut state) as u32), prefix_len).unwrap();
        nets_v4.push(net);
        texts.push(net.to_string());
        let prefix_len = (next(&mut state) % 129) as u8;
        let net = Ipv6Net::new(Ipv6Addr::from_bits(wide(&mut state)), prefix_len).unwrap();
        nets_v6.push(net);
        texts_v6.push(net.to_string());
        let place = (next(&mut state) >> 16) as u32;
        let prefix_len = 24 + (next(&mut state) % 9) as u8;
        near.push(Ipv4Net::new(Ipv4Addr::from_bits(0x0a00_0000 + place), prefix_len).unwrap());
        near_v6.push(Ipv6Net::new(Ipv6Addr::from_bits(place as u128), 96 + prefix_len).unwrap());
    }
    let ip = Ipv4Addr::new(10, 1, 2, 3);
    let ip_v6 = Ipv6Addr::from_bits(0x2001_0db8 << 96 | 1);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..200 {
            let mut count = 0;
            for net in black_box(&nets_v4) {
                if net.contains(black_box(&ip)) {
                    count += 1;
                }
            }
            black_box(count);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("contains, IPv4", best, 200, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..200 {
            let mut count = 0;
            for net in black_box(&nets_v6) {
                if net.contains(black_box(&ip_v6)) {
                    count += 1;
                }
            }
            black_box(count);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("contains, IPv6", best, 200, COUNT);

    let net = Ipv4Net::new(ip, 16).unwrap();
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for host in black_box(&net).hosts() {
            black_box(host);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("hosts of a /16, for each", best, 1, 65534);

    let net = Ipv6Net::new(ip_v6, 112).unwrap();
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for host in black_box(&net).hosts() {
            black_box(host);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("hosts of a /112, for each", best, 1, 65536);

    let net = Ipv4Net::new(ip, 8).unwrap();
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for subnet in black_box(&net).subnets(24).unwrap() {
            black_box(subnet);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("/24 subnets of a /8, for each", best, 1, 65536);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..10 {
            black_box(Ipv4Net::aggregate(black_box(&near)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("aggregate, IPv4, for each", best, 10, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..10 {
            black_box(Ipv6Net::aggregate(black_box(&near_v6)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("aggregate, IPv6, for each", best, 10, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..10 {
            for text in black_box(&texts) {
                let _ = black_box(IpNet::from_str(text));
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("read, IPv4", best, 10, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..10 {
            for text in black_box(&texts_v6) {
                let _ = black_box(IpNet::from_str(text));
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("read, IPv6", best, 10, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..10 {
            for net in black_box(&nets_v4) {
                black_box(net.to_string());
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("write, IPv4", best, 10, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..10 {
            for net in black_box(&nets_v6) {
                black_box(net.to_string());
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("write, IPv6", best, 10, COUNT);
}

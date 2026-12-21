// Copyright 2026 The ipnet-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the library gives for them, as text. This file compiles against this library
// and against the Rust crate, so what it writes says where they differ.

use ipnet::{
    ip_mask_to_prefix, ipv4_mask_to_prefix, ipv6_mask_to_prefix, IpAdd, IpAddrRange, IpBitAnd, IpBitOr, IpNet, IpSub,
    IpSubnets, Ipv4AddrRange, Ipv4Net, Ipv4Subnets, Ipv6AddrRange, Ipv6Net, Ipv6Subnets,
};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::str::FromStr;

pub const GROUPS: usize = 18;

pub const NAMES: [&str; 18] = [
    "IPv4 networks",
    "IPv6 networks",
    "IPv4 contains",
    "IPv6 contains",
    "IPv4 hosts",
    "IPv6 hosts",
    "IPv4 ranges",
    "IPv6 ranges",
    "IPv4 subnets",
    "IPv6 subnets",
    "IPv4 subnets of a range",
    "IPv6 subnets of a range",
    "IPv4 aggregate",
    "IPv6 aggregate",
    "aggregate of both",
    "masks",
    "texts",
    "addresses, both versions",
];

// The least and the largest address of a range. With the Rust crate these are `Iterator::min` and `Iterator::max`, and
// here the range's own `min` and `max`, so either program says which.
pub trait Ends {
    type Ip;
    fn least(self) -> Option<Self::Ip>;
    fn largest(self) -> Option<Self::Ip>;
}

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }

    fn word(&mut self) -> u32 {
        (self.next() >> 32) as u32
    }

    fn wide(&mut self) -> u128 {
        ((self.next() as u128) << 64) | self.next() as u128
    }
}

pub fn group(number: usize) -> Vec<String> {
    let mut random = Random { state: number as u64 };
    let mut out = Vec::new();
    match number {
        0 => networks_v4(&mut random, &mut out),
        1 => networks_v6(&mut random, &mut out),
        2 => contains_v4(&mut random, &mut out),
        3 => contains_v6(&mut random, &mut out),
        4 => hosts_v4(&mut random, &mut out),
        5 => hosts_v6(&mut random, &mut out),
        6 => ranges_v4(&mut random, &mut out),
        7 => ranges_v6(&mut random, &mut out),
        8 => subnets_v4(&mut random, &mut out),
        9 => subnets_v6(&mut random, &mut out),
        10 => cut_v4(&mut random, &mut out),
        11 => cut_v6(&mut random, &mut out),
        12 => aggregate_v4(&mut random, &mut out),
        13 => aggregate_v6(&mut random, &mut out),
        14 => aggregate_both(&mut random, &mut out),
        15 => masks(&mut random, &mut out),
        16 => texts(&mut random, &mut out),
        _ => addresses(&mut random, &mut out),
    }
    out
}

fn v4(bits: u32) -> Ipv4Addr {
    Ipv4Addr::from_bits(bits)
}

fn v6(bits: u128) -> Ipv6Addr {
    Ipv6Addr::from_bits(bits)
}

fn net_v4(bits: u32, prefix_len: u8) -> Ipv4Net {
    match Ipv4Net::new(v4(bits), prefix_len) {
        Ok(net) => net,
        Err(_) => std::process::exit(3),
    }
}

fn net_v6(bits: u128, prefix_len: u8) -> Ipv6Net {
    match Ipv6Net::new(v6(bits), prefix_len) {
        Ok(net) => net,
        Err(_) => std::process::exit(3),
    }
}

// Zero, the largest, each power of two with its neighbours, and random ones.
fn words(random: &mut Random, count: usize) -> Vec<u32> {
    let mut list = Vec::new();
    list.push(0);
    list.push(u32::MAX);
    for i in 0..32 {
        let bit = 1u32 << i;
        list.push(bit);
        list.push(bit - 1);
        list.push(!bit);
        list.push(!(bit - 1));
    }
    for _ in 0..count {
        list.push(random.word());
    }
    list
}

fn wide_words(random: &mut Random, count: usize) -> Vec<u128> {
    let mut list = Vec::new();
    list.push(0);
    list.push(u128::MAX);
    for i in 0..128 {
        let bit = 1u128 << i;
        list.push(bit);
        list.push(bit - 1);
        list.push(!bit);
        list.push(!(bit - 1));
    }
    for _ in 0..count {
        list.push(random.wide());
    }
    list
}

// ---- Networks

fn networks_v4(random: &mut Random, out: &mut Vec<String>) {
    for bits in words(random, 300) {
        for prefix_len in 0..=34 {
            let net = match Ipv4Net::new(v4(bits), prefix_len) {
                Ok(net) => net,
                Err(error) => {
                    out.push(format!("new {} {}: {} {:?}", v4(bits), prefix_len, error, error));
                    continue;
                }
            };
            let either = IpNet::V4(net);
            out.push(format!(
                "{} {:?}: {} {} {} masks {} {}, {} {} first {} {} last {} {} trunc {} {} supernet {:?} {:?}",
                net,
                either,
                net.addr(),
                net.prefix_len(),
                net.max_prefix_len(),
                net.netmask(),
                either.netmask(),
                net.hostmask(),
                either.hostmask(),
                net.network(),
                either.network(),
                net.broadcast(),
                either.broadcast(),
                net.trunc(),
                either.trunc(),
                net.supernet(),
                either.supernet()
            ));
        }
    }
    for prefix_len in 34..=255 {
        out.push(format!("new {}: {}", prefix_len, Ipv4Net::new(v4(0), prefix_len).is_err()));
        out.push(format!("new {}: {}", prefix_len, IpNet::new(IpAddr::V4(v4(0)), prefix_len).is_err()));
    }
    out.push(format!("default {} {}", Ipv4Net::default(), IpNet::default()));
}

fn networks_v6(random: &mut Random, out: &mut Vec<String>) {
    for bits in wide_words(random, 100) {
        for prefix_len in 0..=130 {
            let net = match Ipv6Net::new(v6(bits), prefix_len) {
                Ok(net) => net,
                Err(error) => {
                    out.push(format!("new {} {}: {} {:?}", v6(bits), prefix_len, error, error));
                    continue;
                }
            };
            let either = IpNet::V6(net);
            out.push(format!(
                "{} {:?}: {} {} {} masks {} {}, {} {} first {} {} last {} {} trunc {} {} supernet {:?} {:?}",
                net,
                either,
                net.addr(),
                net.prefix_len(),
                net.max_prefix_len(),
                net.netmask(),
                either.netmask(),
                net.hostmask(),
                either.hostmask(),
                net.network(),
                either.network(),
                net.broadcast(),
                either.broadcast(),
                net.trunc(),
                either.trunc(),
                net.supernet(),
                either.supernet()
            ));
        }
    }
    for prefix_len in 129..=255 {
        out.push(format!("new {}: {}", prefix_len, Ipv6Net::new(v6(0), prefix_len).is_err()));
        out.push(format!("new {}: {}", prefix_len, IpNet::new(IpAddr::V6(v6(0)), prefix_len).is_err()));
    }
    out.push(format!("default {}", Ipv6Net::default()));
}

// ---- What a network contains

fn contains_v4(random: &mut Random, out: &mut Vec<String>) {
    for round in 0..150 {
        let bits = if round == 0 { 0 } else if round == 1 { u32::MAX } else { random.word() };
        for prefix_len in 0..=32 {
            let net = net_v4(bits, prefix_len);
            let first = net.network().to_bits();
            let last = net.broadcast().to_bits();
            let near = bits ^ (1u32 << random.below(32));
            let (before, behind) = (first.wrapping_sub(1), last.wrapping_add(1));
            for ip in [first, last, before, behind, bits, near, random.word(), 0, u32::MAX] {
                let either = IpNet::V4(net);
                let other = net_v4(ip, random.below(33) as u8);
                let close = net_v4(ip, prefix_len);
                out.push(format!(
                    "{} {} {}: {} {} {} {} {} {} {} {} {:?} {:?}",
                    net,
                    v4(ip),
                    other,
                    net.contains(&v4(ip)),
                    either.contains(&IpAddr::V4(v4(ip))),
                    net.contains(&other),
                    other.contains(&net),
                    either.contains(&IpNet::V4(other)),
                    net.is_sibling(&other),
                    net.is_sibling(&close),
                    either.is_sibling(&IpNet::V4(close)),
                    net.cmp(&other),
                    either.cmp(&IpNet::V4(other))
                ));
            }
        }
    }
}

fn contains_v6(random: &mut Random, out: &mut Vec<String>) {
    for round in 0..40 {
        let bits = if round == 0 { 0 } else if round == 1 { u128::MAX } else { random.wide() };
        for prefix_len in 0..=128 {
            let net = net_v6(bits, prefix_len);
            let first = net.network().to_bits();
            let last = net.broadcast().to_bits();
            let near = bits ^ (1u128 << random.below(128));
            let (before, behind) = (first.wrapping_sub(1), last.wrapping_add(1));
            for ip in [first, last, before, behind, bits, near, random.wide(), 0, u128::MAX] {
                let either = IpNet::V6(net);
                let other = net_v6(ip, random.below(129) as u8);
                let close = net_v6(ip, prefix_len);
                out.push(format!(
                    "{} {} {}: {} {} {} {} {} {} {} {} {:?} {:?}",
                    net,
                    v6(ip),
                    other,
                    net.contains(&v6(ip)),
                    either.contains(&IpAddr::V6(v6(ip))),
                    net.contains(&other),
                    other.contains(&net),
                    either.contains(&IpNet::V6(other)),
                    net.is_sibling(&other),
                    net.is_sibling(&close),
                    either.is_sibling(&IpNet::V6(close)),
                    net.cmp(&other),
                    either.cmp(&IpNet::V6(other))
                ));
            }
        }
    }
}

// ---- Hosts and ranges

// The first three and the last three, each from its end.
fn ends_v4(range: Ipv4AddrRange) -> String {
    let mut front = range;
    let mut back = range;
    format!(
        "{:?} {:?} {:?} | {:?} {:?} {:?}",
        front.next(),
        front.next(),
        front.next(),
        back.next_back(),
        back.next_back(),
        back.next_back()
    )
}

fn ends_v6(range: Ipv6AddrRange) -> String {
    let mut front = range;
    let mut back = range;
    format!(
        "{:?} {:?} {:?} | {:?} {:?} {:?}",
        front.next(),
        front.next(),
        front.next(),
        back.next_back(),
        back.next_back(),
        back.next_back()
    )
}

fn hosts_v4(random: &mut Random, out: &mut Vec<String>) {
    for bits in words(random, 60) {
        for prefix_len in 0..=32 {
            let net = net_v4(bits, prefix_len);
            let hosts = net.hosts();
            out.push(format!(
                "{} hosts: {} count {} {:?} {:?} {:?}",
                net,
                ends_v4(hosts),
                hosts.count(),
                hosts.last(),
                hosts.least(),
                hosts.largest()
            ));
            if prefix_len < 23 {
                continue;
            }
            // The whole list, from the front, from the back, and from both in turn.
            let mut all = String::new();
            for ip in net.hosts() {
                all.push_str(&format!("{} ", ip));
            }
            out.push(all);
            let mut all = String::new();
            let mut left = net.hosts();
            while let Some(ip) = left.next_back() {
                all.push_str(&format!("{} ", ip));
            }
            out.push(all);
            let mut all = String::new();
            let mut left = IpNet::V4(net).hosts();
            loop {
                let ip = if random.below(2) == 0 { left.next() } else { left.next_back() };
                match ip {
                    Some(ip) => all.push_str(&format!("{} ", ip)),
                    None => break,
                }
            }
            out.push(all);
        }
    }
}

fn hosts_v6(random: &mut Random, out: &mut Vec<String>) {
    for bits in wide_words(random, 30) {
        for prefix_len in 0..=128 {
            let net = net_v6(bits, prefix_len);
            let hosts = net.hosts();
            out.push(format!(
                "{} hosts: {} count {} {:?} {:?} {:?}",
                net,
                ends_v6(hosts),
                hosts.count(),
                hosts.last(),
                hosts.least(),
                hosts.largest()
            ));
            if prefix_len < 122 {
                continue;
            }
            let mut all = String::new();
            for ip in net.hosts() {
                all.push_str(&format!("{} ", ip));
            }
            out.push(all);
            let mut all = String::new();
            let mut left = net.hosts();
            while let Some(ip) = left.next_back() {
                all.push_str(&format!("{} ", ip));
            }
            out.push(all);
            let mut all = String::new();
            let mut left = IpNet::V6(net).hosts();
            loop {
                let ip = if random.below(2) == 0 { left.next() } else { left.next_back() };
                match ip {
                    Some(ip) => all.push_str(&format!("{} ", ip)),
                    None => break,
                }
            }
            out.push(all);
        }
    }
}

fn ranges_v4(random: &mut Random, out: &mut Vec<String>) {
    for round in 0..6000 {
        let width = random.below(33);
        let room = (random.word() as u64 >> (32 - width)) as u32;
        let start = if round % 4 == 0 { 0 } else { random.word() };
        // Sometimes the end is before the start, and sometimes it is the largest address.
        let end = if round % 4 == 1 { u32::MAX } else { start.wrapping_add(room) };
        let range = Ipv4AddrRange::new(v4(start), v4(end));
        let either = IpAddrRange::from(range);
        out.push(format!(
            "{} to {}: {} count {} {} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
            v4(start),
            v4(end),
            ends_v4(range),
            range.count(),
            either.count(),
            range.size_hint(),
            either.size_hint(),
            range.last(),
            either.last(),
            range.least(),
            range.largest(),
            either.least(),
            either.largest()
        ));
        // A few steps with `nth` from either end, and what is left.
        let mut left = range;
        let mut line = String::new();
        for _ in 0..6 {
            let n = (random.word() >> (random.below(32) as u32)) as usize;
            let ip = if random.below(2) == 0 { left.nth(n) } else { left.nth_back(n) };
            line.push_str(&format!("{} {:?} {}; ", n, ip, ends_v4(left)));
        }
        out.push(line);
        let mut left = either;
        let mut line = String::new();
        for _ in 0..4 {
            let n = random.below(room as u64 / 4 + 2) as usize;
            let ip = if random.below(2) == 0 { left.nth(n) } else { left.nth_back(n) };
            line.push_str(&format!("{} {:?}; ", n, ip));
        }
        out.push(line);
    }
}

fn ranges_v6(random: &mut Random, out: &mut Vec<String>) {
    for round in 0..6000 {
        let width = random.below(129) as u32;
        let room = if width == 0 { 0 } else { random.wide() >> (128 - width) };
        let start = if round % 4 == 0 { 0 } else { random.wide() };
        let end = if round % 4 == 1 { u128::MAX } else { start.wrapping_add(room) };
        let range = Ipv6AddrRange::new(v6(start), v6(end));
        let either = IpAddrRange::from(range);
        out.push(format!(
            "{} to {}: {} count {} {} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
            v6(start),
            v6(end),
            ends_v6(range),
            range.count(),
            either.count(),
            range.size_hint(),
            either.size_hint(),
            range.last(),
            either.last(),
            range.least(),
            range.largest(),
            either.least(),
            either.largest()
        ));
        let mut left = range;
        let mut line = String::new();
        for _ in 0..6 {
            let n = (random.next() >> random.below(64)) as usize;
            let ip = if random.below(2) == 0 { left.nth(n) } else { left.nth_back(n) };
            line.push_str(&format!("{} {:?} {}; ", n, ip, ends_v6(left)));
        }
        out.push(line);
        let mut left = either;
        let mut line = String::new();
        for _ in 0..4 {
            let n = random.below((room as u64 >> 2) + 2) as usize;
            let ip = if random.below(2) == 0 { left.nth(n) } else { left.nth_back(n) };
            line.push_str(&format!("{} {:?}; ", n, ip));
        }
        out.push(line);
    }
}

// ---- Subnets

fn some_subnets(subnets: IpSubnets, most: usize) -> String {
    let mut line = String::new();
    let mut count = 0;
    for net in subnets {
        if count == most {
            line.push_str("...");
            break;
        }
        line.push_str(&format!("{} ", net));
        count += 1;
    }
    line
}

fn subnets_v4(random: &mut Random, out: &mut Vec<String>) {
    for round in 0..60 {
        let bits = if round == 0 { 0 } else if round == 1 { u32::MAX } else { random.word() };
        for prefix_len in 0..=32 {
            let net = net_v4(bits, prefix_len);
            for new_prefix_len in 0..=34 {
                let line = match net.subnets(new_prefix_len) {
                    Ok(subnets) => some_subnets(IpSubnets::from(subnets), 70),
                    Err(error) => format!("{:?}", error),
                };
                out.push(format!("{} {}: {}", net, new_prefix_len, line));
                let line = match IpNet::V4(net).subnets(new_prefix_len) {
                    Ok(subnets) => some_subnets(subnets, 3),
                    Err(error) => format!("{}", error),
                };
                out.push(line);
            }
        }
    }
}

fn subnets_v6(random: &mut Random, out: &mut Vec<String>) {
    for round in 0..6 {
        let bits = if round == 0 { 0 } else if round == 1 { u128::MAX } else { random.wide() };
        for prefix_len in 0..=128 {
            let net = net_v6(bits, prefix_len);
            for new_prefix_len in 0..=130 {
                let line = match net.subnets(new_prefix_len) {
                    Ok(subnets) => some_subnets(IpSubnets::from(subnets), 18),
                    Err(error) => format!("{:?}", error),
                };
                out.push(format!("{} {}: {}", net, new_prefix_len, line));
                let line = match IpNet::V6(net).subnets(new_prefix_len) {
                    Ok(subnets) => some_subnets(subnets, 3),
                    Err(error) => format!("{}", error),
                };
                out.push(line);
            }
        }
    }
}

fn cut_v4(random: &mut Random, out: &mut Vec<String>) {
    for round in 0..10000 {
        let room = random.word() >> random.below(32);
        let start = if round % 5 == 0 { 0 } else { random.word() };
        let end = if round % 5 == 1 { u32::MAX } else { start.wrapping_add(room) };
        let min_prefix_len = if round % 2 == 0 { 0 } else { random.below(33) as u8 };
        // `new` of this library needs it, and `random` doesn't promise it.
        if min_prefix_len > 32 {
            continue;
        }
        let subnets = Ipv4Subnets::new(v4(start), v4(end), min_prefix_len);
        let line = some_subnets(IpSubnets::from(subnets), 70);
        out.push(format!("{} to {} from /{}: {}", v4(start), v4(end), min_prefix_len, line));
    }
}

fn cut_v6(random: &mut Random, out: &mut Vec<String>) {
    for round in 0..4000 {
        let room = random.wide() >> random.below(128);
        let start = if round % 5 == 0 { 0 } else { random.wide() };
        let end = if round % 5 == 1 { u128::MAX } else { start.wrapping_add(room) };
        let min_prefix_len = if round % 2 == 0 { 0 } else { random.below(129) as u8 };
        // `new` of this library needs it, and `random` doesn't promise it.
        if min_prefix_len > 128 {
            continue;
        }
        let subnets = Ipv6Subnets::new(v6(start), v6(end), min_prefix_len);
        let line = some_subnets(IpSubnets::from(subnets), 256);
        out.push(format!("{} to {} from /{}: {}", v6(start), v6(end), min_prefix_len, line));
    }
}

// ---- Aggregation

// Networks that lie near to each other, so that many of them touch or overlap. Some are at the end of all addresses.
fn near_v4(random: &mut Random, count: usize) -> Vec<Ipv4Net> {
    let spread = random.below(33) as u32;
    let base = if random.below(3) == 0 { u32::MAX } else { random.word() };
    let least = 32 - spread.min(32);
    let mut nets = Vec::new();
    for _ in 0..count {
        let moved = if spread == 0 { 0 } else { random.word() >> (32 - spread) };
        let prefix_len = least + random.below(spread as u64 + 1) as u32;
        nets.push(net_v4(base ^ moved, prefix_len as u8));
    }
    nets
}

fn near_v6(random: &mut Random, count: usize) -> Vec<Ipv6Net> {
    // Half of them within a few bits, so that they touch.
    let spread = if random.below(2) == 0 { random.below(9) as u32 } else { random.below(129) as u32 };
    let base = if random.below(3) == 0 { u128::MAX } else { random.wide() };
    let least = 128 - spread;
    let mut nets = Vec::new();
    for _ in 0..count {
        let moved = if spread == 0 { 0 } else { random.wide() >> (128 - spread) };
        let prefix_len = least + random.below(spread as u64 + 1) as u32;
        nets.push(net_v6(base ^ moved, prefix_len as u8));
    }
    nets
}

fn aggregate_v4(random: &mut Random, out: &mut Vec<String>) {
    for round in 0..12000 {
        let count = random.below(if round % 10 == 0 { 100 } else { 12 }) as usize;
        let nets = near_v4(random, count);
        out.push(format!("{:?}: {:?}", nets, Ipv4Net::aggregate(&nets)));
    }
}

fn aggregate_v6(random: &mut Random, out: &mut Vec<String>) {
    for round in 0..8000 {
        let count = random.below(if round % 10 == 0 { 100 } else { 12 }) as usize;
        let nets = near_v6(random, count);
        out.push(format!("{:?}: {:?}", nets, Ipv6Net::aggregate(&nets)));
    }
}

fn aggregate_both(random: &mut Random, out: &mut Vec<String>) {
    for _ in 0..4000 {
        let count = random.below(10) as usize;
        let mut nets = Vec::new();
        for net in near_v4(random, count) {
            nets.push(IpNet::V4(net));
        }
        let count = random.below(10) as usize;
        for net in near_v6(random, count) {
            // In any order.
            let at = random.below(nets.len() as u64 + 1) as usize;
            nets.push(IpNet::V6(net));
            let last = nets.len() - 1;
            nets.swap(at, last);
        }
        out.push(format!("{:?}: {:?}", nets, IpNet::aggregate(&nets)));
    }
}

// ---- Masks

fn mask_v4(mask: u32, out: &mut Vec<String>) {
    let ip = v4(0x0a010203);
    out.push(format!(
        "{}: {:?} {:?} {:?} {:?} {:?}",
        v4(mask),
        ipv4_mask_to_prefix(v4(mask)),
        ip_mask_to_prefix(IpAddr::V4(v4(mask))),
        Ipv4Net::with_netmask(ip, v4(mask)),
        IpNet::with_netmask(IpAddr::V4(ip), IpAddr::V4(v4(mask))),
        IpNet::with_netmask(IpAddr::V6(v6(5)), IpAddr::V4(v4(mask)))
    ));
}

fn mask_v6(mask: u128, out: &mut Vec<String>) {
    let ip = v6(0x20010db8_00000000_00000000_00000001);
    out.push(format!(
        "{}: {:?} {:?} {:?} {:?} {:?}",
        v6(mask),
        ipv6_mask_to_prefix(v6(mask)),
        ip_mask_to_prefix(IpAddr::V6(v6(mask))),
        Ipv6Net::with_netmask(ip, v6(mask)),
        IpNet::with_netmask(IpAddr::V6(ip), IpAddr::V6(v6(mask))),
        IpNet::with_netmask(IpAddr::V4(v4(5)), IpAddr::V6(v6(mask)))
    ));
}

fn masks(random: &mut Random, out: &mut Vec<String>) {
    for mask in words(random, 500) {
        mask_v4(mask, out);
    }
    for mask in wide_words(random, 500) {
        mask_v6(mask, out);
    }
    // One bit of a mask is wrong.
    for prefix_len in 0..=32 {
        let mask = net_v4(0, prefix_len).netmask().to_bits();
        for i in 0..32 {
            mask_v4(mask ^ (1u32 << i), out);
        }
    }
    for prefix_len in 0..=128 {
        let mask = net_v6(0, prefix_len).netmask().to_bits();
        for i in 0..128 {
            mask_v6(mask ^ (1u128 << i), out);
        }
    }
}

// ---- Texts

fn read(text: &str, out: &mut Vec<String>) {
    let mut line = format!("{:?}: ", text);
    match Ipv4Net::from_str(text) {
        Ok(net) => line.push_str(&format!("{} {}, ", net.addr(), net.prefix_len())),
        Err(error) => line.push_str(&format!("{}, ", error)),
    }
    match Ipv6Net::from_str(text) {
        Ok(net) => line.push_str(&format!("{} {}, ", net.addr(), net.prefix_len())),
        Err(error) => line.push_str(&format!("{:?}, ", error)),
    }
    match IpNet::from_str(text) {
        Ok(net) => line.push_str(&format!("{} {}", net.addr(), net.prefix_len())),
        Err(error) => line.push_str(&format!("{} {:?}", error, error)),
    }
    out.push(line);
}

const HOSTS: [&str; 34] = [
    "",
    "0.0.0.0",
    "10.1.2.3",
    "255.255.255.255",
    "256.0.0.0",
    "1.2.3",
    "1.2.3.4.5",
    "01.2.3.4",
    "1.2.3.4 ",
    " 1.2.3.4",
    "1..2.3",
    "1.2.3.4/",
    "/1.2.3.4",
    "1.2.3.4/8",
    "::",
    "::1",
    "1::",
    "2001:db8::1",
    "2001:DB8::1",
    "2001:0db8:0000:0000:0000:0000:0000:0001",
    "02001:db8::1",
    "1:2:3:4:5:6:7:8",
    "1:2:3:4:5:6:7",
    "1:2:3:4:5:6:7:8:9",
    "1::2::3",
    ":::",
    "::ffff:1.2.3.4",
    "::1.2.3.4",
    "1.2.3.4::",
    "fe80::1%1",
    "[::1]",
    "g::1",
    "é",
    "0x10.0.0.0",
];

const LENGTHS: [&str; 34] = [
    "",
    "0",
    "00",
    "000",
    "0000",
    "1",
    "01",
    "001",
    "0001",
    "8",
    "08",
    "9",
    "31",
    "32",
    "032",
    "33",
    "99",
    "100",
    "127",
    "128",
    "0128",
    "129",
    "255",
    "256",
    "999",
    "1000",
    "+8",
    "-1",
    " 8",
    "8 ",
    "8/",
    "a",
    "８",
    "4294967304",
];

fn texts(random: &mut Random, out: &mut Vec<String>) {
    for host in HOSTS {
        read(host, out);
        for length in LENGTHS {
            read(&format!("{}/{}", host, length), out);
        }
    }
    // What is written is read again, and then with one character put in, taken out or changed.
    let marks = "0123456789/.:abcfgF +-%é";
    for round in 0..12000 {
        let net = if round % 2 == 0 {
            IpNet::V4(net_v4(random.word(), random.below(33) as u8))
        } else {
            // Some with a run of zeros, and some that hold an IPv4 address.
            let bits = random.wide();
            let bits = match random.below(4) {
                0 => bits,
                1 => bits & (u128::MAX << random.below(128)),
                2 => bits & (u128::MAX >> random.below(128)),
                _ => 0xffff_0000_0000 | (bits & 0xffff_ffff),
            };
            IpNet::V6(net_v6(bits, random.below(129) as u8))
        };
        let text = net.to_string();
        read(&text, out);
        let mut chars: Vec<char> = Vec::new();
        for c in text.chars() {
            chars.push(c);
        }
        let mut marked: Vec<char> = Vec::new();
        for c in marks.chars() {
            marked.push(c);
        }
        let at = random.below(chars.len() as u64) as usize;
        let mark = marked[random.below(marked.len() as u64) as usize];
        let way = random.below(3);
        let mut changed = String::new();
        for i in 0..chars.len() {
            if i == at {
                if way == 0 {
                    changed.push(mark);
                    changed.push(chars[i]);
                } else if way == 1 {
                    changed.push(mark);
                }
            } else {
                changed.push(chars[i]);
            }
        }
        read(&changed, out);
    }
}

// ---- Arithmetic on addresses, conversions, and networks of different versions

fn addresses(random: &mut Random, out: &mut Vec<String>) {
    let list = words(random, 60);
    for &a in &list {
        for &b in &list {
            out.push(format!(
                "{} {}: {} {} {} {} {} {} {}",
                a,
                b,
                IpAdd::saturating_add(v4(a), b),
                IpSub::saturating_sub(v4(a), b),
                IpSub::saturating_sub(v4(a), v4(b)),
                IpBitAnd::bitand(v4(a), b),
                IpBitAnd::bitand(v4(a), v4(b)),
                IpBitOr::bitor(v4(a), b),
                IpBitOr::bitor(v4(a), v4(b))
            ));
        }
    }
    for a in wide_words(random, 60) {
        for i in 0..40 {
            let b = if i % 2 == 0 { random.wide() } else { random.wide() >> random.below(128) };
            out.push(format!(
                "{} {}: {} {} {} {} {} {} {}",
                a,
                b,
                IpAdd::saturating_add(v6(a), b),
                IpSub::saturating_sub(v6(a), b),
                IpSub::saturating_sub(v6(a), v6(b)),
                IpBitAnd::bitand(v6(a), b),
                IpBitAnd::bitand(v6(a), v6(b)),
                IpBitOr::bitor(v6(a), b),
                IpBitOr::bitor(v6(a), v6(b))
            ));
        }
    }
    for _ in 0..3000 {
        let ip = random.word();
        let wide = random.wide() >> random.below(128);
        let a = net_v4(ip, random.below(33) as u8);
        let b = net_v6(wide, random.below(129) as u8);
        let one = IpNet::from(a);
        let two = IpNet::from(b);
        out.push(format!(
            "{} {}: {} {} {} {} {} {:?} {:?} {} {} {} {} {} {}",
            one,
            two,
            one.contains(&two),
            two.contains(&one),
            one.contains(&IpAddr::V6(v6(wide))),
            two.contains(&IpAddr::V4(v4(ip))),
            one.is_sibling(&two),
            one.cmp(&two),
            two.cmp(&one),
            one == two,
            Ipv4Net::from(v4(ip)),
            Ipv6Net::from(v6(wide)),
            IpNet::from(IpAddr::V4(v4(ip))),
            one.max_prefix_len(),
            two.prefix_len()
        ));
    }
}

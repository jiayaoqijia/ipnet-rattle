---
name: ipnet-rattle
description: "Use ipnet-rattle, proved IPv4 and IPv6 networks for Rattle. Use when Rattle code (.rt files) works with networks such as 10.0.0.0/8 or fd00::/8: allow lists, whether an address is in a network, netmasks, hosts, subnets, joining lists of networks, or reading and writing them, when porting Rust code that uses the `ipnet` crate, or when a proof has to say which addresses a network has."
license: GPL-3.0-only
---

# ipnet-rattle

`Ipv4Net`, `Ipv6Net` and `IpNet`, with their iterators and `aggregate`. The contracts are proved, so your own proofs can
build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `ipnet-rattle`. If there is none, clone `https://github.com/jiayaoqijia/ipnet-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "ipnet_rattle")
   local_path_override(module_name = "ipnet_rattle", path = "../ipnet-rattle")
   ```

3. Add `"@ipnet_rattle//ipnet"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use ipnet::{IpNet, Ipv4Net};
use std::net::Ipv4Addr;
use std::str::FromStr;

let net = Ipv4Net::from_str("10.1.2.3/8").unwrap();             // the address is kept: net.addr() is 10.1.2.3
let same = Ipv4Net::new(Ipv4Addr::new(10, 0, 0, 0), 8);         // Ok(10.0.0.0/8)
let clean = net.trunc();                                        // 10.0.0.0/8
let inside = net.contains(&Ipv4Addr::new(10, 200, 0, 1));       // true, and `&other_net` works too

for host in net.hosts() { }
for part in net.subnets(16).unwrap() { }                        // 10.0.0.0/16, 10.1.0.0/16, ..

let either = IpNet::from_str("fd00::/8").unwrap();              // IPv4 or IPv6
let short = IpNet::aggregate(&vec![either, IpNet::from(net)]);  // takes a `&Vec`
```

- **Bits after the prefix are kept**, so `10.1.2.3/8` and `10.0.0.0/8` have the same addresses but aren't equal. Call
  `trunc` before you compare them.
- **`contains` takes a reference** to an address or a network. One of the other version is never in it, and that goes
  for `::ffff:10.0.0.1` and `10.0.0.0/8` too.
- **`hosts` leaves out the first and the last address** of an IPv4 network whose length is below 31. In IPv6 it never
  does.
- **`subnets` is an error** if the new length is less than that of the network, or too large.
- **`min` and `max` of a range** are called as `range.min()`, and not as `Iterator::min(range)` as in Rust.
- **`count` of an IPv6 range** is modulo 2^64.
- **`Ipv4Subnets::new(start, end, min_prefix_len)`** needs `min_prefix_len ≤ 32`, and the one for IPv6 `≤ 128`.
- **Serde isn't there.** Use `to_string` and `from_str`.

## Prove with it

`Rattle.ipnet.specs` has the definitions. An address is an `ℕ`, and a network is a record `Net` with `addr` and
`prefix_len`. For either version, `inl` is IPv4 and `inr` is IPv6. `w` is 32 or 128.

| Word | Meaning |
|:--|:--|
| `Has w net ip`, `HasEither net ip` | The address is in the network |
| `Includes w outer inner`, `IncludesEither` | Every address of `inner` is in `outer` |
| `network w net`, `broadcast w net`, `size w net` | The first and the last address, and how many there are |
| `netmask`, `hostmask`, `trunc`, `supernet`, `AreSiblings` | As the functions of these names |
| `addresses range` | The list that a range gives |
| `hosts_v4 net`, `hosts_v6 net`, `subnets w net length` | The lists of `hosts` and `subnets` |
| `cover w made` | The list that `Ipv4Subnets` or `Ipv6Subnets` gives |
| `SomeHas w nets ip` | One of the networks has the address |
| `IsAggregate w nets result` | What `aggregate` promises, with the fields `same`, `rise`, `truncated` and `shortest` |
| `IsNetV4 text net`, `IsNetV6 text net`, `IsNet text net` | The text stands for the network |
| `net_v4_text net`, `net_v6_text net`, `net_text net` | What `Display` writes |

After a call, the facts are:

| Call | The fact |
|:--|:--|
| `net.contains(&ip)` | `result ≡ true ↔ Has 32 net.now ip.now`, or with `HasEither` for an `IpNet` |
| `net.hosts()` | `addresses result ≡ hosts_v4 net.now` |
| `range.next()` | `TakesFirst addresses`: the list before is the item in front of the list after, or both are empty |
| `Ipv4Net::from_str(text)` | `(net : Net) → result ≡ Ok net ↔ IsNetV4 text.now net` |
| `Ipv4Net::aggregate(&nets)` | `IsAggregate 32 nets.now result` |

`Rattle.ipnet.specs.Lemmas` has `net_v4_is_read` and `net_v6_is_read`: what is written stands for the same network. With
the fact about `from_str`, they show that it gives this network back.

[`example/proofs`](../../example/proofs) shows how to prove a loop over a list of networks.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.

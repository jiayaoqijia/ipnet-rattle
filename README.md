<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">ipnet-rattle</h1>

<p align="center">
  <strong>IPv4 and IPv6 networks, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/krisprice/ipnet"><code>ipnet</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20ipnet%202.12.3-802%2C594%20cases-blue" alt="tested against ipnet 2.12.3: 802,594 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/krisprice/ipnet"><img src="https://img.shields.io/badge/port%20of-ipnet-dea584?logo=rust&amp;logoColor=white" alt="port of: ipnet" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody
> has audited this code for security.
>
> The addresses, the networks, the iterators, `aggregate` and the texts are proved. That the results are also those of
> the Rust crate, and the messages of the errors, are only tested. That reading a text always ends isn't proved. Serde,
> Schemars and heapless are [missing](#what-is-missing).

A network such as `10.0.0.0/8` stands for all addresses that begin with the same 8 bits. Proxies, firewalls and HTTP
clients have lists of them, which say who may connect and where a request may go. An off-by-one there lets the wrong
address in. Here it is proved that `contains` is right for every network and every address, and so is everything else
that the library works out from them.

```rust
use ipnet::Ipv4Net;
use std::net::Ipv4Addr;
use std::str::FromStr;

let net = Ipv4Net::from_str("10.1.2.3/8").unwrap();
assert!(net.network() == Ipv4Addr::new(10, 0, 0, 0));
assert!(net.broadcast() == Ipv4Addr::new(10, 255, 255, 255));
assert!(net.contains(&Ipv4Addr::new(10, 200, 0, 1)));
assert!(!net.contains(&Ipv4Addr::new(11, 0, 0, 0)));

for host in Ipv4Net::from_str("192.168.0.0/29").unwrap().hosts() {
    println!("{}", host);       // 192.168.0.1 to 192.168.0.6
}
```

| Claim | Basis |
|:--|:--|
| Each function gives exactly what the definition says, for every network and every address, and nothing reads or writes memory that it shouldn't | **Proved** |
| `aggregate` gives sorted networks with the same addresses as its input, no two of which share an address, and no shorter list has these addresses | **Proved** |
| It gives the same results as the Rust crate, in 802,594 cases | **Tested** |
| It is 1.2 to 10 times as fast as the Rust crate in ten of the eleven benchmarks. `aggregate` of IPv6 networks takes 1.4 times as long | **Measured**, on one machine |

The Rust crate is widely used. On 21 December 2026, crates.io counted 868 million downloads of it and 995 crates that
depend on it. Among these are `hickory-resolver`, `hickory-proto` and `cap-primitives`, and as an option `hyper-util`,
`sqlx-postgres` and `kube-client`.

**Related work.** [telotonet/rattle-cidr](https://github.com/telotonet/rattle-cidr/tree/9d5774345941e69b70591a3ae409079451b70f5d)
has IPv4 networks in Rattle too, with a search for the longest prefix that matches, proved against a definition with
numbers. This one has the interface of the Rust crate, for both versions of IP.

## Features

- **Proved from a definition with numbers.** An address is a number, and a network is an address with a prefix length.
  The definition has no masks and no bits.
- **IPv4, IPv6 and either of them**, with `Ipv4Net`, `Ipv6Net` and `IpNet`.
- **Iterators over hosts and subnets**, with `nth`, `count`, `last`, `min` and `max` proved too, and those over
  addresses also from the back.
- **The shortest list** from `aggregate`, and that no list is shorter is proved.
- **Texts**, such as `10.0.0.0/8` and `fd00::/8`: what is written, what can be read, and that nothing else can.
- **The interface of the Rust crate**, with the same names.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it:

```bash
git clone https://github.com/jiayaoqijia/ipnet-rattle.git
cd ipnet-rattle
```

Check every proof, and run the example:

```bash
bazel build //...
bazel run //example

# Write what the Rust crate gives for each test case. This needs only Rust.
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/ipnet.txt

# Compare the proved program with it
bazel run //tests/vector_test -- $PWD/tests/vectors/ipnet.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a minute or two more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "ipnet_rattle")
local_path_override(module_name = "ipnet_rattle", path = "../ipnet-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@ipnet_rattle//ipnet",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`ipnet/specs/Nets.antt`](ipnet/specs/Nets.antt). An address is a number below 2<sup>w</sup>,
where `w` is 32 or 128, and `/` drops the remainder:

```
size w net = 2 ^ (w - net.prefix_len)                          -- how many addresses it has

network w net = net.addr / size w net * size w net             -- the first one
broadcast w net = network w net + (size w net - 1)             -- the last one
Has w net ip = network w net ≤ ip × ip ≤ broadcast w net       -- `×` means "and"

netmask w net = 2 ^ w - size w net
hostmask w net = size w net - 1

Includes w outer inner = (ip : ℕ) → Has w inner ip → Has w outer ip
```

The iterators and `aggregate` are in [`Lists.antt`](ipnet/specs/Lists.antt). `row start count` is the list of so many
numbers from `start` on, and `blocks` is the same for networks of one length:

```
hosts_v4 net =
    cond (ltb net.prefix_len 31)
      (row (network 32 net + 1) (size 32 net - 2))             -- without the first and the last address
      (row (network 32 net) (size 32 net))                     -- a /31 has two hosts, and a /32 has one
hosts_v6 net = row (network 128 net) (size 128 net)

subnets w net prefix_len = blocks w prefix_len (network w net) (2 ^ (prefix_len - net.prefix_len))

record IsAggregate (w : ℕ) (nets result : List Net) where
  same : SameAddresses w nets result
  rise : RiseFrom w 0 result                                   -- each begins after the end of the one before
  truncated : AreTruncated w result                            -- no bit is set after the prefix
  shortest : (other : List Net) → SameAddresses w nets other → length result ≤ length other
```

[`Text.antt`](ipnet/specs/Text.antt) says how a network is written and read. The texts of the addresses are those of
Rattle's standard library.

```mermaid
flowchart LR
    src["<b>ipnet/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>ipnet/specs</b><br/>what a network is"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>ipnet/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `new`, `new_assert` | The network, or for a prefix length above 32 or 128 an error. `new_assert` panics then, and only then |
| `with_netmask`, `ip_mask_to_prefix` and the other two | The prefix length of the mask. It is an error exactly if the mask is that of none, or too long for the address |
| `netmask`, `hostmask`, `network`, `broadcast`, `trunc`, `supernet` | The number or the network of the definition |
| `contains` | `true` exactly if the address is in the network, or if every address of the other network is. One of the other version never is |
| `is_sibling` | `true` exactly if both have the same length, which isn't 0, and the same supernet |
| `hosts`, `subnets` | An iterator over exactly the list of the definition. `subnets` gives an error exactly if the new length is less than that of the network, or too large |
| `next`, `next_back`, `nth`, `nth_back` of the ranges, and `next` of the subnets | The first or the last of what is left, or the one with `n` before it, and what is left then. So a loop gives each once and in order, and it ends |
| `count`, `last`, `min`, `max` of the ranges | The number of addresses modulo 2<sup>64</sup>, the last, the least and the greatest |
| `Ipv4Subnets::new`, `Ipv6Subnets::new` | The largest network that begins at the start and doesn't go past the end, then the largest behind it, and so on. None is larger than you allow |
| `aggregate` | What `IsAggregate` says above. For `IpNet`, first the IPv4 networks and then those of IPv6 |
| `Display`, `Debug`, `to_string` | The text of the address, a slash, and the prefix length without a zero in front |
| `from_str` | The network that the text stands for, or an error exactly if it stands for none |
| `saturating_add`, `saturating_sub`, `bitand`, `bitor` | The number, no smaller than 0 and no larger than the largest address |

Nothing panics, except for `new_assert` as its documentation says. Every call ends, but for `from_str` that isn't
proved, since the standard library doesn't promise it for reading an address.
[`ipnet/specs/Lemmas.antt`](ipnet/specs/Lemmas.antt) has a law for callers: what is written stands for the same network
again, so `from_str` gives it back.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`ipnet/src`](ipnet/src), and the definition above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known. `sort_unstable`, and the reading and writing of an address, are from the
  standard library.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `ipnet` | 1,367 | 523 | 3,551 |

Much of the code is there twice, for IPv4 and for IPv6, and so are the proofs about it. The longest proof is that no
list is shorter than the one from `aggregate`.

## Design

**`contains` compares numbers.** The first address of the network comes from a mask, and the address has to lie between
it and the last one.

**`aggregate` works on pairs of a first and a last address.** It sorts them, joins those that touch or overlap, and
cuts what comes out into as few networks as possible:

```mermaid
flowchart LR
    in["networks"] --> pairs["<b>pairs</b><br/>first and last address"]
    pairs --> sort["sorted by<br/>the first address"]
    sort --> join{"does the next one<br/>touch or overlap?"}
    join -- "yes" --> grow["the pair grows"]
    grow --> join
    join -- "no, or none is left" --> cut["<b>cut into networks</b><br/>the largest that fits,<br/>then the next"]
    cut --> join
    cut --> out["the shortest list"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class pairs,sort,join,grow,cut step
    class out done
```

Why is it the shortest? Each network of the result begins where any network has to begin that has its first address, and
no address that isn't given. So every other list has a network that begins within it. The networks of the result share
no address, so these are all different.

**Reading** splits the text at the last slash. The digits behind it are read here, and the address in front of it by the
standard library:

```mermaid
flowchart LR
    text["text"] --> slash{"a slash?"}
    slash -- "no" --> bad["AddrParseError"]
    slash -- "yes" --> digits{"digits for<br/>0 to 32 or 128?"}
    digits -- "no" --> bad
    digits -- "yes" --> host{"an address?"}
    host -- "no" --> bad
    host -- "yes" --> net["the network"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class slash,digits,host step
    class net done
    class bad bad
```

## API

| Part | Available |
|:--|:--|
| `Ipv4Net`, `Ipv6Net`, `IpNet` | `new`, `new_assert`, `with_netmask`, `addr`, `prefix_len`, `max_prefix_len`, `netmask`, `hostmask`, `network`, `broadcast`, `trunc`, `supernet`, `is_sibling`, `contains`, `hosts`, `subnets`, `aggregate` |
| Their traits | `Clone`, `Copy`, `Debug`, `Default`, `Display`, `FromStr`, `Hash`, `Eq`, `Ord` and `From` an address, and for `IpNet` also `From` the other two |
| Iterators | `Ipv4AddrRange`, `Ipv6AddrRange`, `IpAddrRange`, `Ipv4Subnets`, `Ipv6Subnets`, `IpSubnets` |
| Masks | `ip_mask_to_prefix`, `ipv4_mask_to_prefix`, `ipv6_mask_to_prefix` |
| Traits for addresses | `IpAdd`, `IpSub`, `IpBitAnd`, `IpBitOr`, and `Contains` for `contains` |
| Errors | `PrefixLenError` and `AddrParseError`, with `Clone`, `Debug`, `Display`, `Eq` and `std::error::Error` |

### What is missing

- The features `serde`, `schemars` and `heapless`, and a `no_std` build.

### What is different

- `min` and `max` of the address ranges are functions of the type. In Rust they belong to `Iterator`, where you have to
  write `Iterator::min(range)`, because `Ord` has a `min` too.
- `Ipv4Subnets::new` needs a `min_prefix_len` of at most 32, and `Ipv6Subnets::new` one of at most 128. A program that
  can't show this doesn't build. The Rust crate accepts more, and then `next` can panic, which its documentation
  doesn't say.
- The errors are also `Copy`.

In some details the documentation of the Rust crate says less or something else than its code does, and this port does
what the code does:

- A prefix length may have zeros in front, as long as it has at most two digits for IPv4 and three for IPv6. So
  `10.0.0.0/08` can be read, and `10.0.0.0/008` can't.
- A text may have bits set after the prefix, as in `10.1.2.3/8`, and they are kept. `trunc` clears them.
- `hosts` of an IPv4 network gives the first and the last address not only for the length 31 but also for 32, where they
  are the same one.
- `is_sibling` is `true` for a network and itself, unless its length is 0.
- `count` of an IPv6 range is modulo 2<sup>64</sup>, so for all addresses together it is 0. A debug build of the Rust
  crate may panic instead.

## Use it with an AI model

[`skills/ipnet-rattle`](skills/ipnet-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/ipnet-rattle
/plugin install ipnet-rattle@ipnet-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/ipnet-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a list of networks from a file, and prove that an address in none of them is refused.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`ipnet/src`](ipnet/src) | The code, with its contracts |
| [`ipnet/specs`](ipnet/specs) | The definition, and a law for callers |
| [`ipnet/proofs`](ipnet/proofs) | The proofs |
| [`example`](example) | An allow list with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate gives |
| [`tests/vector_test`](tests/vector_test) | The test cases, and the proved program that compares |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The same [source](tests/vector_test/src/cases.rs) is compiled with the Rust crate and with this library. It goes over
802,594 cases and writes a line about each, and the proved program compares its lines with those of the Rust crate
2.12.3. Among the cases are:

- every prefix length of both versions, with zero, the largest address, each power of two and its neighbours, and random
  addresses: masks, first and last address, supernet, hosts and texts
- `contains` for the first and the last address of a network, for the ones before and behind them, and for random ones
- the whole list of hosts of small networks, from the front, from the back and from both in turn
- `nth` and `nth_back` on ranges of every size, also with an end before the start
- `subnets` for every pair of lengths, and ranges cut into networks
- `aggregate` on 24,000 random lists of up to 99 networks, most of which touch or overlap
- each mask, and each mask with one wrong bit
- 1,190 pairs of an address and a prefix length, many of them malformed, and 24,000 texts of random networks, half of
  them with one character put in, taken out or changed

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- in the networks:
  - `new` accepts a prefix length of 33
  - `new_assert` does too
  - the netmask is one bit short
  - `broadcast` gives the first address
  - `supernet` keeps the old address
  - two networks of different lengths can be siblings
- in `contains` and `hosts`:
  - the last address isn't in the network
  - the first address isn't in the network
  - for another network, only its first address is looked at
  - an IPv4 network has every IPv6 address
  - a /31 loses its hosts
  - a /30 has its first and last address as hosts
- in the ranges:
  - `next` stops before the last address
  - `next_back` steps by two
  - `nth` is one too far
  - `count` forgets one
- in the subnets:
  - they are smaller than they could be
  - 0.0.0.0/32 comes after the largest address
  - one more network comes after 0.0.0.0/32
- in `aggregate`:
  - networks are joined over a gap of one address
  - neighbours aren't joined
  - a joined pair ends where the next one begins
  - a new pair keeps the old end
  - the IPv6 networks come first
- in the texts:
  - a colon is written in place of the slash
  - a prefix length for IPv4 may have three digits
  - 33 is a prefix length
  - no digits at all are read as 0
  - a colon is read as a digit
  - each digit counts for one more than it should

Each was refused because a contract was no longer proved, or a proof no longer fitted a value in the code. Eight more
were refused too, among them an `aggregate` that doesn't sort and a mask with a hole. They aren't counted: some proofs
name the steps of the code, and those may have failed only because a step had another name. The sources without the bugs
build again.

The messages of the errors and `size_hint` have no contract. The build accepted a wrong word in a message and a
`size_hint` that is one too large, and the tests found both.

</details>

## Benchmarks

One call, or one item where the table says so, and the lower the better. `Rust` is `ipnet` 2.12.3, compiled by rustc
1.97 with LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Operation | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `contains`, IPv4 | 2.06 ns | 2.43 ns | 2.89 ns |
| `contains`, IPv6 | 3.64 ns | 6.72 ns | 6.57 ns |
| hosts of a /16, for each | 0.46 ns | 4.64 ns | 2.87 ns |
| hosts of a /112, for each | 1.20 ns | 5.71 ns | 7.77 ns |
| /24 subnets of a /8, for each | 4.63 ns | 9.33 ns | 8.14 ns |
| `aggregate`, IPv4, for each network | 24.6 ns | 31.6 ns | 32.0 ns |
| `aggregate`, IPv6, for each network | 75.3 ns | 53.4 ns | 51.8 ns |
| read an IPv4 network | 50.1 ns | 75.0 ns | 74.2 ns |
| read an IPv6 network | 192 ns | 387 ns | 393 ns |
| write an IPv4 network | 118 ns | 195 ns | 205 ns |
| write an IPv6 network | 219 ns | 407 ns | 407 ns |

Measured on an Intel Xeon at 2.2 GHz that other programs used too. Each number is the least of 75 measurements, 15 in
each of 5 runs.

`cargo run --release --manifest-path bench/rust/Cargo.toml` and `bazel run //bench` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `ipnet` there.

### Is `::ffff:10.0.0.1` in `10.0.0.0/8`?

No. It is an IPv6 address, and an IPv4 network has none of these. If you check addresses that others give you, turn such
an address into an IPv4 one first, or have networks of both versions in your list.

### Is my allow list right if `contains` is?

Only if the list says what you mean. A proof can't know which networks you want to let in. [`example`](example) proves
that a list lets in exactly the addresses of its networks.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //ipnet:ipnet.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/ipnet-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

ipnet-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`ipnet`](https://github.com/krisprice/ipnet), which is under the MIT or Apache-2.0 license, as you
choose. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).

# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function gives exactly the numbers of the definition**, for every address and every prefix length: the masks, the
first and the last address, the supernet, and whether two networks are siblings. The contracts are in
[`ipnet/src/v4.rt`](ipnet/src/v4.rt), [`v6.rt`](ipnet/src/v6.rt) and [`net.rt`](ipnet/src/net.rt), and the definition is
in [`ipnet/specs/Nets.antt`](ipnet/specs/Nets.antt).

**`contains` is right for every address.** It is `true` exactly if the address lies from the first to the last one of
the network. For another network, it is `true` exactly if every address of that one does.

**The iterators give exactly the listed items.** Each call of `next` takes the first item of the list and leaves the
rest, and each call of `next_back` takes the last one. So a loop sees each once, in order, and ends. `nth` and
`nth_back` pass over as many as they should. The lists are in [`ipnet/specs/Lists.antt`](ipnet/specs/Lists.antt).

**`aggregate` gives the shortest list.** It has exactly the addresses of the input. Its networks are sorted, share no
address and have no bit set after the prefix, and no list of networks with the same addresses is shorter.

**Texts are written and read as the definition says**, which is in [`ipnet/specs/Text.antt`](ipnet/specs/Text.antt).
`from_str` gives a network exactly if the text stands for it, and an error exactly if it stands for none. What is
written stands for the same network again, by [`ipnet/specs/Lemmas.antt`](ipnet/specs/Lemmas.antt).

**Nothing panics**, but for `new_assert` with a prefix length that is too large. Everything ends, but for `from_str`
that isn't proved.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does reading a text always end? | The contract of `from_str` holds if it ends. The standard library doesn't promise that reading an address ends, so neither does this |
| Does it behave as the Rust crate does? | 802,594 cases give the same results. The contracts say nothing of the crate |
| Is an error's message right? | The tests compare it with that of the Rust crate. It has no contract |
| Is `size_hint` right? | The tests compare it with that of the Rust crate. It has no contract of its own |
| How many addresses does `count` find in a very large IPv6 range? | The number modulo 2<sup>64</sup>, and that is proved |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** It is about 180 lines, with the lists, `aggregate` and the texts.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library. The text of an
  address is defined there, too.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.

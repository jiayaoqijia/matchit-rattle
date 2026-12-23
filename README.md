<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">matchit-rattle</h1>

<p align="center">
  <strong>A URL router, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/ibraheemdev/matchit"><code>matchit</code></a>, the router under axum, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20matchit%200.9.2-64%2C741%20checks-blue" alt="tested against matchit 0.9.2: 64,741 checks" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/ibraheemdev/matchit"><img src="https://img.shields.io/badge/port%20of-matchit-dea584?logo=rust&amp;logoColor=white" alt="port of: matchit" /></a>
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
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Proved:** `at` searches a tree of the routes, and gives the value and the parameters of exactly the route that the
> [definition](#the-definition) picks among those inserted, and `NotFound` exactly when it picks none; `at_mut` does the
> same and lets the value be changed. `insert` refuses exactly the routes that are wrong or conflict by the definition,
> and then changes nothing. `remove` takes out the route written as it was inserted, gives its value and leaves the
> others as they were. `merge` inserts the other router's routes in order, as `insert` would. Each parameter's value
> starts and ends inside the path, `Params::get_bytes` gives its bytes for each name that the match has, and
> `Params::iter` yields each name with the bytes of its value, in the route's order, and then nothing. A lookup
> allocates nothing. Every function ends without a panic, for any route and any path (`#![total]`).
>
> **Only tested:** that the definition is what the crate does; it follows the rules of the crate's documentation, and
> the [tests](#tests) compare the two. Of 13,463 routes made to clash, the two disagree on 592: one keeps the route and
> the other refuses it. Where both keep the same routes, every lookup agrees. Also only tested: that each value starts and ends between two
> characters. `Params::get` checks it, and gives the text, or `None` where a value would cut a character; in the tests it never gave `None`. A proof would
> need a fact about the parser that isn't proved yet: that each static part and suffix of a route is whole UTF-8.
>
> **Missing:** the crate's speed. A lookup takes about 2.8 times as long, 213 ns against 75 ns for the 130 routes of
> the [benchmark](#benchmarks): the tree has an edge for each byte, where the crate's joins a run of bytes into one
> node. `insert` still compares the new route with every route that is there, as the definition does, and `remove`
> builds the tree again. The tree has no priorities, since the order of its edges stands in for them.
> `Params::iter` gives names and values as bytes, where the crate's gives text. `Conflict { with }` holds the text
> of the route that is there, as it was inserted.

A router maps paths to values by routes with parameters, such as `/users/{id}` or `/static/{*path}`. When several routes
match one path, the most specific one wins: a static byte before a parameter, and a parameter with a longer suffix
before one with a shorter. Routes that the order can't tell apart are refused when they are inserted. This library has
the crate's route syntax, its order and its conflict rules, and proves that each lookup follows them.

```rust
use matchit::Router;

let mut router = Router::new();
router.insert("/home", "Welcome!")?;
router.insert("/users/{id}", "A user")?;
router.insert("/images/img-{id}.png", "An image")?;

let m = router.at("/users/978")?;
assert!(*m.value == "A user");
assert!(m.params.get("id") == Some("978"));
assert!(router.at("/users").is_err());
```

| Claim | Basis |
|:--|:--|
| `at` gives exactly the route that the definition picks, with its parameters, or `NotFound` when none matches | **Proved**, for every route set and path |
| `insert` refuses exactly the wrong and conflicting routes of the definition; `remove` and `merge` do what the definition says | **Proved** |
| Every function ends, nothing panics or overflows, and no index is out of bounds (`#![total]` at the crate root) | **Proved** |
| The answers of `at` and `remove` are the crate's, in 64,741 checks on route sets with close prefixes | **Tested** |
| A lookup takes about 2.8 times as long as the crate's, and inserting 37 times | **Measured**, on one machine |

**Related work.** As far as we know, nobody else has a URL router in Rattle.

## Features

- **Routes** with the crate's syntax: static parts, `{name}` with a prefix and a suffix in its segment, such as
  `/img-{id}.png`, a catch-all `{*rest}` at the end, and `{{` and `}}` for literal braces.
- **The crate's order** when routes overlap: static bytes first, then parameters with the longest suffix that fits, then
  plain parameters and catch-alls.
- **The crate's conflict rules**, from its documentation, with the reason for a refusal: `Conflict`,
  `InvalidParamSegment`, `InvalidParam` or `InvalidCatchAll`.
- **`Router`**: `new`, `insert`, `at`, `at_mut`, `remove`, `merge`, `len`; **`Params`**: `get`, `get_bytes`, `iter`,
  `len`, `is_empty`, `found` and `path`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`, and Rust 1.85 or later for the comparison with the crate. Rattle has no package manager and no binary
release, so build its compiler from source first. That takes four to six hours, needs [rustup](https://rustup.rs) and
32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/matchit-rattle.git
cd matchit-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/matchit.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/matchit.txt
```

The first build also checks the proofs of Rattle's standard library, which took about a quarter of an hour on 8
cores. This library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "matchit_rattle")
local_path_override(module_name = "matchit_rattle", path = "../matchit-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@matchit_rattle//matchit",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails.

### The definition

This is what the contracts rest on, from [`matchit/specs/Lib.antt`](matchit/specs/Lib.antt). It speaks of routes and
paths only, not of a tree, so it can be read against the crate's
[documentation](https://docs.rs/matchit/0.9.2/matchit/). A path and a route are lists of bytes.

```
A route, read from the left: {{ and }} are a brace each. Then it is a list of parts:
    Static bytes        bytes that the path has to have
    Param name suffix   {name}, and the bytes after it up to and with the next /, or to the end
    CatchAll name       {*name}, at the end

It is wrong with
    InvalidParam        a { without its }, a } alone, {} or {*}, a * or / in a name after its first byte;
and else, at the first place from the left that is wrong, with
    InvalidCatchAll     something after a catch-all
    InvalidParamSegment two parameters in one segment

A path matches the parts when, from the left:
    Static s            the path goes on with s
    Param n suffix      the path's segment, up to and with its next /, ends with suffix and is longer;
                        at the end of the route the segment may have no /. The value is the segment
                        without the suffix, so it is never empty and has no /
    CatchAll n          the rest of the path, which isn't empty

A route's tokens: each static byte, each parameter with its suffix, the catch-all.

Blocked: a route isn't tried for a path if another route has the same tokens up to a parameter, and
    there a longer suffix fits the path's segment. The router takes the longest suffix that fits.

The winner, among the routes that match and aren't blocked: the first in the order of their tokens,
    where at the first place they differ a byte comes before a parameter, a parameter before a
    catch-all, and a smaller byte first. Two parameters with other suffixes aren't ordered: one of
    them is blocked. Of two equal ones, the one inserted first.

Two routes conflict if they are the same but for the names, or if at the first segment where they
    differ both have a parameter and
        with the same bytes before it, one is a parameter and the other a catch-all, or
        one has bytes before its parameter and the other has bytes after its own.
```

The contracts in [`matchit/src/router.rt`](matchit/src/router.rt) say that `at` gives `winner`, that `insert` gives
`parse`'s error or the first route that `conflicts`, and so on. Each function of
[`matching.rt`](matchit/src/matching.rt), [`parse.rt`](matchit/src/parse.rt) and [`trie.rt`](matchit/src/trie.rt) is
proved to compute one definition.

The tree isn't part of the definition. The router keeps it beside the list of routes, and its invariant, `Rep`, says
that the tree is in order and that its keys are the routes' tokens, each with the place of the first route that has
them. The proofs show that `search` on such a tree gives the place of the route that `winner` picks, and that `insert`
and `remove` keep the invariant.

```mermaid
flowchart LR
    src["<b>matchit/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>matchit/specs</b><br/>routes, matching,<br/>order, conflicts"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>matchit/proofs</b><br/>answers to the goals"] --> antt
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
| `Router::insert` | If `parse` gives an error, that error. Else, if a route that is there `conflicts` with it, `Conflict` with the first such route's text. Else `Ok`, and the route, its text and its value are added at the end. On an error nothing changes |
| `Router::at` | `NotFound` if `winner` picks no route; else the value of the route that it picks, and its parameters: each name with where its value starts and ends in the path. It searches the tree, and the parameters keep the route found and read it along the path when asked, so nothing is allocated |
| `Router::at_mut` | The same, and only that value may change |
| `Router::remove` | If the route, written with the same names, is there, its value, and the route is taken out of the lists; else `None`, and nothing changes |
| `Router::merge` | Inserts the other router's routes in the order they were inserted there, as `insert` would, and gives the errors of those that it refused, in that order |
| `Params::get` | The value of the first parameter with that name, as the text between its start and its end, or `None` if no parameter has it |
| `Params::get_bytes` | The bytes of the first parameter with that name, which are there for each name that the match has, or `None` if no parameter has it |
| `Params::iter` | Each parameter's name and the bytes of its value, in the order of the route, and then nothing |
| `Params::found`, `len`, `is_empty`, `path` | What the match found |

Every function ends, nothing panics, overflows or reads out of bounds, for any route and any path. The crate root has
`#![total]`. [`matchit/specs/Lemmas/Routes.antt`](matchit/specs/Lemmas/Routes.antt) has laws for callers:

| Lemma | Says |
|:--|:--|
| `same-starts` | A path that starts with a static part and has nothing after it is that part |
| `winner-static` | With one static route, a path finds it exactly when it is that route, with no parameters |

The theorems about the tree, in [`matchit/proofs`](matchit/proofs):

| Theorem | Says |
|:--|:--|
| `search-finds` | On a tree in order, `search` gives a key that matches the path, that no key blocks, and that comes before every other such key |
| `search-winner` | If the tree holds the routes' tokens, `search` gives the place of the route that `winner` picks, and that route matches |
| `find-ins`, `good-ins` | `ins` adds one key with its place, keeps the place of a key that is there, and keeps the tree in order |
| `rep-push`, `rep-grow` | The tree after `insert`, and the tree that `remove` builds, hold the routes' tokens |
| `matches-inside` | Each parameter that a match finds starts and ends inside the path |
| `width-seek` | A route that matches has one parameter for each parameter and catch-all, and `seek`, which reads the route along the path without checking it, finds the same value as a lookup in what the match found |

The proof of [`example`](example) cites `winner-static`, for a function that tells whether a path is `/health`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`matchit/src`](matchit/src), and the definition above.
- **That the definition is the crate's.** The tests compare them, and the comparison is only as good as its cases.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 996 | 479 | 1,595 |

The code follows the definition, one function for each of its parts, so most goals are proved by Rattle's tactic
without help. Most of the proofs are about the tree: that a search in a tree that is in order gives the key that the
definition picks among its keys, that this key's route is the winner, and that inserting keeps the tree in order with
the right keys. The rest are the sizes that show each recursion ends, and the answers of the router's goals.

## Design

**Inserting.** The route is read into parts, and compared with each route that is there. A route is kept with its parts,
its text and its value, in three lists of the same length, and its tokens go into the tree with its place:

```mermaid
flowchart LR
    text["route text"] --> unescape["<b>unescape</b><br/>{{ and }}"]
    unescape --> lex["<b>lex</b><br/>names in braces"]
    lex --> build["<b>build</b><br/>Static, Param, CatchAll"]
    build --> conf{"<b>conflicts</b><br/>with a route there?"}
    conf -- "no" --> keep["added to the lists,<br/>its tokens to the tree"]
    conf -- "yes" --> err["Conflict"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class unescape,lex,build,conf step
    class keep done
```

**The tree.** Each level is a list of edges, in the order of the definition: bytes, then parameters with the longest
suffix first, then the catch-all. An edge has a token and the level below it, and a route's place ends its tokens.
`insert` takes the tree by value and gives the new one, so no code holds a path into it. `remove` builds it again from
the list.

```mermaid
flowchart TB
    root(("root")) -- "/" --> l1(("·"))
    l1 -- "u" --> u(("·"))
    l1 -- "{p}.png" --> png(("·"))
    l1 -- "{p}" --> p(("·"))
    l1 -- "{*rest}" --> all["route 3"]
    u -- "...s/" --> us(("·"))
    us -- "{id}" --> id["route 0"]
    png --> r1["route 1"]
    p --> r2["route 2"]
    classDef route fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class id,r1,r2,all route
```

**Looking up.** `search` walks the tree with the path. At a byte it takes the edge with that byte, and tries the next
edges if that leads nowhere. At the first parameter whose suffix fits the segment it goes down, and if that leads
nowhere only the catch-all of the level is left, since a longer suffix that fits blocks the shorter ones. The place that
it finds is the route that `winner` picks. `at` gives the value and `Params`, which keeps the path and that route; a
parameter is found when it is asked for, by reading the route along the path, so a lookup allocates nothing.

The crate walks its radix tree in the same order. It joins a run of bytes into one node and has priorities for its
children, where this tree has an edge for each byte and keeps its edges in order; that is why a lookup here is slower.

## API

| Part | Available |
|:--|:--|
| `Router<V>` | `new`, `insert(&str, V)`, `at(&str)`, `at_mut(&str)`, `remove(&str)`, `merge(Router<V>)`, `len` |
| `Match<'r, 'p, V>` | Fields `value`, which is `&V` from `at` and `&mut V` from `at_mut`, and `params` |
| `Params<'r, 'p>` | `get(&str)`, `get_bytes(&str)`, `iter`, `len`, `is_empty`, `found` (each name, and where its value starts and ends), `path` |
| `Iter<'r, 'p>` | An iterator of `(&[u8], &[u8])`: each parameter's name and the bytes of its value |
| `InsertError` | `Conflict { with }`, `InvalidParamSegment`, `InvalidParam`, `InvalidCatchAll` |
| `MatchError` | `NotFound` |
| `MergeError` | The errors of the routes that `merge` refused, in order |

### What is missing

- The crate's choice of routes to keep, in every case: `insert` follows the rules as the documentation states them, and
  of 13,463 routes in the tests, made to clash, 592 are kept by one of the two and refused by the other. 254 more are
  refused by both, with another reason. So when you move from the crate, check that every `insert` of yours succeeds.
- The crate's speed: the tree has an edge for each byte.
- A proof that each value starts and ends between two characters; `get` checks it.
- `Params::iter` yields bytes, `(&[u8], &[u8])`, where the crate's `ParamsIter` yields `(&str, &str)`.
- `insert` takes a `&str`, not any `impl Into<String>`.
- `Conflict { with }` holds the text of the route that is there, as it was inserted. The crate builds the text from its
  tree, up to where the two routes meet, so the tests compare only the kind of error.
- `Clone`, `Debug`, `Default` and `Display`.

## Use it with an AI model

[`skills/matchit-rattle`](skills/matchit-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/matchit-rattle
/plugin install matchit-rattle@matchit-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/matchit-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Route the paths of a small API to handlers, and prove that `/health` always reaches the health check.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`matchit/src`](matchit/src) | The code, with its contracts |
| [`matchit/specs`](matchit/specs) | The definition of routes, matching, the order and conflicts, and laws for callers |
| [`matchit/proofs`](matchit/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust, and the crate's list of GitHub API routes |

## Tests

The proved program replays 3,000 sets of 1 to 8 routes made from close pieces, such as `/a{p}`, `/ab{p}`, `/{p}a`,
`/{p}.png`, `/a{p}b`, `/{{a}}` and `/{*rest}`, so that many share a prefix, with some that are wrong on purpose. For
each set it asks `at` three times as many paths as there are routes, made from the routes with values for the
parameters, half of them with a small change: a byte taken out or put in, or a slash at the end. Then it removes a
route, sometimes written with other names, and asks the same paths again.

It compares what `insert` gives for each route with the crate 0.9.2, and prints how many routes both routers kept or
refused alike. On the sets where both kept the same routes, it compares the value and every parameter's name, start,
end and text that `at` gives, that `get` gives the text and `get_bytes` its bytes, that `iter` yields each name
with its bytes in order, and what `remove` gives: 64,741 checks, and none failed. The router that the crate answers
with is made from the routes that it kept. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>25 planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time, and the
build refused each, with the contract of the function that has the bug or a proof that fails for a value it shows:

- `at` always gives `NotFound`
- `at_mut` lends the first value, not the one of the route found
- `insert` always refuses with `InvalidParam`
- `insert` puts the route into the tree with the wrong place
- `remove` gives the first value, not the one of the route removed
- `remove` builds the tree with places that start at 1
- `merge` drops the errors
- the tree puts a parameter before a static byte
- the tree puts a shorter suffix before a longer one
- a catch-all goes into the tree as a parameter
- of two routes with the same tokens, the tree keeps the later one
- `search` doesn't go back to the next edge when a static byte leads nowhere
- `search` gives a catch-all an empty rest
- a parameter's value takes its suffix too
- a parameter's value may be empty
- `Params::get` passes over a catch-all's name
- `Params::get` gives a parameter's value with its suffix
- `Params::get_bytes` gives an empty value
- `Params::len` counts the static parts too
- `Params::iter` stops after the first parameter
- `Params::iter` gives a catch-all an empty value
- a parameter's name may have a `*`
- an escaped brace opens a parameter
- a catch-all and a parameter with the same prefix don't clash
- a slash doesn't start a new segment when two routes are compared for a conflict

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `matchit` 0.9.2, compiled by rustc 1.97 with LTO. The routes are the 130
GitHub API routes of the crate's own benchmark, in [`bench/github.txt`](bench/github.txt), and each path is a route
with its parameters filled in.

| Call | This crate | Rust |
|:--|--:|--:|
| `insert`, all 130 routes | 4.9 ms | **131 µs** |
| `at`, one path | 213 ns | **75 ns** |
| `at`, the 27 static paths | 101 ns | |
| `at`, the 103 paths with parameters | 184 ns | |

These are the best of 9 runs, in the fastest of three, on a shared cloud machine (Intel Xeon at 2.2 GHz) that was
busy with other builds: in the other two `at` took up to 362 ns here and 101 ns in Rust, so small differences mean
little. A lookup walks a tree with an edge for each byte, where the crate's tree joins a run of bytes into one node.
`insert` compares the new route with every route that is there, as the definition does, and that is most of its
time. `bazel run //bench -- $PWD/bench/github.txt` and `cargo run --release -- ../github.txt` in `bench/rust` run the
same loops.

The bench also times paths of 1,000, 2,000 and 4,000 pieces. A path that a parameter takes whole, such as
`/a…png` for `/{p}.png`, takes time in proportion to its length: 4.6, 9.1 and 18 µs. Paths that leave the tree early
take the same time at each length.

## FAQ

### Can I use it in a web server?

Not yet in production: Rattle is a research preview, and this code has had no audit. A lookup takes about 2.8 times
as long as the crate's, some 200 ns, which is small next to the rest of a request.

### Can someone make my router slow?

A lookup walks the tree with the path. Each edge is reached by one way only, so it is tried at most once, and a try
reads at most a segment of the path: whatever the path, a lookup is bounded by the number of edges times the length
of the path. The bench's
long paths take time in proportion to their length. The routes are chosen by you.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `matchit` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definition in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //matchit:matchit.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/matchit-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

matchit-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface, the route syntax, the order and the conflict rules follow [`matchit`](https://github.com/ibraheemdev/matchit),
copyright (c) 2025 Ibraheem Ahmed, under the MIT license; the crate grew from
[httprouter](https://github.com/julienschmidt/httprouter) by Julien Schmidt. The routes of the benchmark are the
crate's. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).

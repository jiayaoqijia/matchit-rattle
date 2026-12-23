# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `matchit`

Copyright (c) 2025 Ibraheem Ahmed, under the [MIT](licenses/matchit/LICENSE) license. Parts of the crate grew from
httprouter, copyright (c) 2013 Julien Schmidt, under the [BSD 3-Clause](licenses/matchit/LICENSE.httprouter) license.

| Files | Follow |
|:--|:--|
| `matchit/src/router.rt`, `params.rt`, `error.rt` | The interface of `matchit` 0.9.2: the names of the types, their fields and their methods, and the four kinds of `InsertError` |
| `matchit/specs/Lib.antt`, `matchit/src/parse.rt`, `matching.rt` | The route syntax, the order of routes and the conflict rules, as the crate's documentation states them and its tree walks them |
| `bench/github.txt` | The 130 GitHub API routes of the crate's `benches/bench.rs` |

No code of the crate's radix tree is in this repository. `tests/oracle` and `bench/rust` depend on the crate, and
`cargo` downloads it.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.

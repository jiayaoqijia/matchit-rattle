---
name: matchit-rattle
description: "Use matchit-rattle, a proved URL router for Rattle. Use when Rattle code (.rt files) maps request paths to handlers or values by routes with parameters such as `/users/{id}` or `/static/{*path}`, when porting Rust code that uses `matchit` (the router under axum), or when a proof has to say which route a path reaches and with what parameters."
license: GPL-3.0-only
---

# matchit-rattle

A URL router with the syntax, the order and the conflict rules of the Rust crate `matchit` 0.9.2. Its contracts are
proved against a definition of routes that doesn't mention a tree, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `matchit-rattle`. If there is none, clone `https://github.com/jiayaoqijia/matchit-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "matchit_rattle")
   local_path_override(module_name = "matchit_rattle", path = "../matchit-rattle")
   ```

3. Add `"@matchit_rattle//matchit"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Route

```rattle
use matchit::Router;

let mut router = Router::new();
match router.insert("/users/{id}", 1) {
    Ok(()) => {}
    Err(_) => {}                                   // InsertError: Conflict { with }, InvalidParamSegment, ...
}
match router.at("/users/978") {
    Ok(m) => {
        let user = *m.value;                       // 1
        let id = m.params.get("id");               // Some("978")
    }
    Err(_) => {}                                   // MatchError::NotFound
}
```

- **Syntax**: static parts; `{name}`, which takes a whole segment or the bytes between a prefix and a suffix in it,
  such as `/img-{id}.png`; `{*rest}` at the end, which takes the rest of the path, never empty; `{{` and `}}` for
  literal braces. One parameter a segment.
- **Order**: a static byte wins over a parameter, and at a parameter the longest suffix that fits wins. So
  `/users/me` beats `/users/{id}`, and `/{x}.png` beats `/{x}` for `/a.png`.
- **Conflicts**: the same route with other names; a parameter and a catch-all with the same prefix; a parameter with a
  prefix and one with a suffix in the same place. `insert` refuses those and changes nothing.
- **`remove`** takes the route written as it was inserted, with the same names.
- `insert` takes a `&str`. `at_mut` gives `&mut V`. `merge` inserts another router's routes.
- A lookup searches a tree of the routes and allocates nothing. It takes about 213 ns for 130 routes, 2.8 times the
  crate's time.
- `m.params.get(name)` gives `Option<&str>`, and is proved `None` only where a value would cut a character, which the
  tests never saw. `m.params.get_bytes(name)` gives `Option<&[u8]>`, proved `Some` for each name that the match has.
  `m.params.iter()` yields `(&[u8], &[u8])`, each name with the bytes of its value, in order; the crate's yields
  `(&str, &str)`.

## Prove with it

A `Router<V>` is seen as `specs.State V`: the routes' parts, their texts and their values, in the order they were
inserted (`.0`, `.1`, `.2`). `Rattle.matchit.specs` has the definitions:

| Word | Meaning |
|:--|:--|
| `parse route` | `Ok parts`, a list of `Static bytes`, `Param name suffix` and `CatchAll name`, or the `InsertError` |
| `matches parts at rest` | The parameters, each `(name, start, end)`, if the rest of the path from `at` matches |
| `winner routes path` | `Some (place, parameters, key)` of the route that the path reaches, or `None` |
| `conflicts a b` | The two routes can't be told apart by the order |
| `first_conflict routes parts 0` | The place of the first route there that conflicts |
| `removal routes route` | The place of the route to remove |

After `let r = router.at(path)`, `known.at.ensures` says: if `winner router.0 path` is `None`, then `r` is
`Err NotFound`; if it is `Some w`, then `r` is `Ok m`, the value of `m` is the one at place `w.0`, and
`m.params.found ≡ w.1`. After `router.insert(route, v)`, `known.insert.ensures` says what `parse` and `first_conflict`
give and how the three lists change.

`Rattle.matchit.specs.Lemmas.Routes` has laws for callers:

| Lemma | Says |
|:--|:--|
| `same-starts s p` | `starts s p && eqb (length (drop (length s) p)) 0 ≡ same s p` |
| `winner-static s path` | With the one route `[ Static s ]`, `winner` is `Some (0, [], s)` exactly when `same s path` |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) cites `winner-static`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about a quarter of an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.

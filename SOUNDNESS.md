# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**A lookup gives the route that the definition picks.** `Router::at` gives `NotFound` exactly when `winner` of
[`matchit/specs/Lib.antt`](matchit/specs/Lib.antt) picks no route, and else the value of the route that it picks, with
each parameter's name and where its value starts and ends in the path. `at_mut` gives the same, and only that value
may change. Both search a tree of the routes' tokens, which isn't part of the definition: the proofs show that the
router's tree stays in order with the routes' tokens as its keys, and that its search gives the place of `winner`'s
route.

**`insert` refuses exactly what the definition refuses.** A route that `parse` finds wrong gets that error, one that
`conflicts` with a route that is there gets `Conflict` with the first such route, and in both cases nothing changes.
Else the route is added at the end.

**`remove` and `merge` do what the definition says.** `remove` takes out the route written with the same names and
gives its value, and leaves the others in their order. `merge` inserts the other router's routes in order, as `insert`
would, and gives the errors of those that it refused.

**`Params::get` gives the first value with that name**, as the text between its start and its end, or `None` if no
parameter has the name or if that text would cut a character. **`Params::get_bytes`** gives the bytes of the first
value with that name, which are there for each name that the match has: each value starts and ends inside the path.
**`Params::iter`** yields each name with the bytes of its value, in the order of the route, and then nothing. The
parameters keep the route that matched and read it along the path when asked, so a lookup allocates nothing; the
proofs show that this reading gives what the match found.

**No index is out of bounds, and nothing overflows**, in every function, for any route and any path.

**Every function ends and nothing panics.** The crate root has `#![total]`, and each recursion has a size that shrinks.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is the definition what the crate does? | It follows the crate's documented rules, and the tests compare `insert`, `at` and `remove` with the crate on 3,000 route sets |
| Does each parameter start and end between two characters? | The tests find that it does. The proof of `get` allows a `None` where it wouldn't; it would need a fact about the parser, that each static part and suffix of a route is whole UTF-8. `get_bytes` gives the bytes in any case |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved. A lookup searches the tree and then matches one route |
| Does the time depend on the data? | Yes, on the routes and on the path |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of routes, matching, the order and conflicts.** It is about 200 lines in
  [`matchit/specs/Lib.antt`](matchit/specs/Lib.antt), and the [README](README.md#the-definition) says it in words.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **Rattle**: AnTT's checker, the front end that reads the source, the contracts of the standard library, and the model
  of the processor and of Linux.

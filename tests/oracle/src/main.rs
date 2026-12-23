// Copyright 2026 The matchit-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `matchit` 0.9.2.
//!
//! The file is numbers in base 10, apart by spaces and line breaks; a text is its length and its bytes. A case starts
//! with the number of its routes, then each route and what `insert` gave for it: 0 for `Ok`, then 1 to 4 for
//! `Conflict`, `InvalidParamSegment`, `InvalidParam` and `InvalidCatchAll`. Then come the paths: their number, then
//! each path and its answer, 0 if `at` gave `NotFound`, else 1 + the place of the route in the case and the parameters:
//! their number, then each name and where its value starts and ends in the path. Then 1 and a route to remove with
//! what `remove` gave, 0 for `None` or 1 + the place of the route; or 0 if the case removes nothing. Last, the answers
//! for the same paths after the removal.
//!
//! The router that answers `at` and `remove` is made by inserting only the routes that the crate kept. Routes are made
//! from close pieces, so that many share prefixes, and paths from the routes, half of them with a small change.

use matchit::{InsertError, Router};
use std::io::Write;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.below(xs.len())]
    }
}

const STATIC: &[&str] = &["a", "b", "ab", "abc", "x", "a.png", "é", "users", "user"];
const SEGMENT: &[&str] =
    &["{p}", "{q}", "a{p}", "ab{p}", "{p}a", "{p}.png", "{p}b", "a{p}b", "b{p}c", "{{a}}", "{{", "}}x", "a{p}.png"];
const LAST: &[&str] = &["{*rest}", "{*path}", "a{*rest}"];
const WRONG: &[&str] = &["{}", "{*}", "{a", "a}", "{a}{b}", "{a/b}", "{a*b}", "{p}x{q}", "{*r}{p}"];

fn route(r: &mut Random) -> String {
    let n = 1 + r.below(3);
    let mut s = String::new();
    let mut names = 0;
    for i in 0..n {
        s.push('/');
        let k = r.below(20);
        let mut seg = if k < 9 {
            r.pick(STATIC).to_string()
        } else if k < 18 {
            r.pick(SEGMENT).to_string()
        } else if k < 19 && i + 1 == n {
            r.pick(LAST).to_string()
        } else {
            r.pick(WRONG).to_string()
        };
        // Names differ within a route, mostly.
        if seg.contains("{p}") {
            names += 1;
            seg = seg.replace("{p}", &format!("{{p{}}}", if r.below(4) == 0 { 0 } else { names }));
        }
        if seg.contains("{q}") {
            names += 1;
            seg = seg.replace("{q}", &format!("{{q{}}}", names));
        }
        s.push_str(&seg);
    }
    if r.below(5) == 0 {
        s.push('/');
    }
    if r.below(30) == 0 {
        s.push_str("/{*rest}/x");
    }
    s
}

/// A path from a route: each parameter gets a value, and an escaped brace becomes one brace.
fn fill(r: &mut Random, route: &str) -> String {
    let b = route.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        if (b[i] == b'{' || b[i] == b'}') && i + 1 < b.len() && b[i + 1] == b[i] {
            out.push(b[i] as char);
            i += 2;
            continue;
        }
        if b[i] == b'{' {
            let star = i + 1 < b.len() && b[i + 1] == b'*';
            while i < b.len() && b[i] != b'}' {
                i += 1;
            }
            i += 1;
            out.push_str(if star {
                r.pick(&["x", "a/b", "a.png", "b/c/", "é/"])
            } else {
                r.pick(&["1", "x", "ab", "a.png", "b", "é", "a.pn", "png", "c"])
            });
            continue;
        }
        let c = route[i..].chars().next().unwrap();
        out.push(c);
        i += c.len_utf8();
    }
    out
}

fn change(r: &mut Random, p: &str) -> String {
    let mut v: Vec<char> = p.chars().collect();
    match r.below(6) {
        0 if !v.is_empty() => {
            let i = r.below(v.len());
            v.remove(i);
        }
        1 => {
            let i = r.below(v.len() + 1);
            v.insert(i, r.pick(&["/", "a", ".", "b"]).chars().next().unwrap());
        }
        2 => v.push('/'),
        3 if v.last() == Some(&'/') => {
            v.pop();
        }
        _ => {}
    }
    v.into_iter().collect()
}

fn text(out: &mut String, s: &str) {
    out.push_str(&s.len().to_string());
    for b in s.bytes() {
        out.push(' ');
        out.push_str(&b.to_string());
    }
    out.push('\n');
}

fn verdict(result: &Result<(), InsertError>) -> usize {
    match result {
        Ok(()) => 0,
        Err(InsertError::Conflict { .. }) => 1,
        Err(InsertError::InvalidParamSegment) => 2,
        Err(InsertError::InvalidParam) => 3,
        Err(InsertError::InvalidCatchAll) => 4,
        Err(_) => 5,
    }
}

fn answer(out: &mut String, router: &Router<usize>, path: &str) {
    match router.at(path) {
        Err(_) => out.push_str("0\n"),
        Ok(m) => {
            out.push_str(&format!("{} {}\n", 1 + *m.value, m.params.len()));
            for (name, value) in m.params.iter() {
                text(out, name);
                let start = value.as_ptr() as usize - path.as_ptr() as usize;
                out.push_str(&format!("{} {}\n", start, start + value.len()));
            }
        }
    }
}

fn main() {
    let cases: usize = std::env::args().nth(1).map(|s| s.parse().unwrap()).unwrap_or(3000);
    let mut r = Random(20261223);
    let mut out = String::new();
    let mut written = 0;
    while written < cases {
        let n = 1 + r.below(8);
        let routes: Vec<String> = (0..n).map(|_| route(&mut r)).collect();
        let mut first = Router::new();
        let verdicts: Vec<usize> = routes.iter().enumerate().map(|(i, s)| verdict(&first.insert(s.clone(), i))).collect();
        let mut router = Router::new();
        let mut again = true;
        for (i, s) in routes.iter().enumerate() {
            if verdicts[i] == 0 {
                again &= router.insert(s.clone(), i).is_ok();
            }
        }
        let paths: Vec<String> = (0..3 * n)
            .map(|_| {
                let k = r.below(n);
                let p = fill(&mut r, &routes[k]);
                if r.below(2) == 0 { p } else { change(&mut r, &p) }
            })
            .collect();
        let gone = routes[r.below(n)].clone();
        let gone = if r.below(4) == 0 { gone.replace("{p", "{z") } else { gone };
        // A case is kept if the routes that the crate kept are kept again when they are inserted alone.
        if !again {
            continue;
        }
        out.push_str(&format!("{}\n", n));
        for (s, v) in routes.iter().zip(&verdicts) {
            text(&mut out, s);
            out.push_str(&format!("{}\n", v));
        }
        out.push_str(&format!("{}\n", paths.len()));
        for p in &paths {
            text(&mut out, p);
            answer(&mut out, &router, p);
        }
        // Escaped braces are asked of `insert` and `at`; `remove` is asked of the cases without them.
        if routes.iter().any(|s| s.contains("{{") || s.contains("}}")) {
            out.push_str("0\n");
        } else {
            out.push_str("1\n");
            text(&mut out, &gone);
            match router.remove(gone.clone()) {
                Some(v) => out.push_str(&format!("{}\n", 1 + v)),
                None => out.push_str("0\n"),
            }
        }
        for p in &paths {
            answer(&mut out, &router, p);
        }
        written += 1;
    }
    std::io::stdout().write_all(out.as_bytes()).unwrap();
}

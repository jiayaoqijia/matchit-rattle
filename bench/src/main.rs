// Copyright 2026 The matchit-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times inserting the GitHub API routes of bench/github.txt and looking up a path of each. This one runs the port;
// bench/rust runs the same loops with the Rust crate. Name the file, or run it from the repository's root.

use std::hint::black_box;
use std::time::Instant;

use matchit::Router;

const RUNS: usize = 9;

fn main() {
    let file = std::env::args().nth(1).unwrap_or(String::from("bench/github.txt"));
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(_) => {
            println!("cannot read {}", file);
            std::process::exit(2);
        }
    };
    let routes: Vec<&str> = text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).collect();
    let paths: Vec<String> =
        routes.iter().map(|r| r.replace("{p1}", "p1").replace("{p2}", "p2").replace("{p3}", "p3").replace("{p4}", "p4")).collect();
    let mut best_insert = u64::MAX;
    let mut best_at = u64::MAX;
    let mut found = 0;
    for _ in 0..RUNS {
        let start = Instant::now();
        let mut router = Router::new();
        for (i, r) in routes.iter().enumerate() {
            let _ = router.insert(r, i);
        }
        let took = start.elapsed().as_nanos() as u64;
        if took < best_insert {
            best_insert = took;
        }
        let start = Instant::now();
        found = 0;
        for _ in 0..100 {
            for p in &paths {
                if black_box(router.at(black_box(p))).is_ok() {
                    found += 1;
                }
            }
        }
        let took = start.elapsed().as_nanos() as u64 / (100 * paths.len()) as u64;
        if took < best_at {
            best_at = took;
        }
    }
    println!("port: {} routes inserted in {} us; at: {} ns a path, {} of {} found", routes.len(), best_insert / 1000, best_at, found / 100, paths.len());
    split(&router_of(&routes), &routes, &paths);
    growth();
}

fn router_of(routes: &Vec<&str>) -> Router<usize> {
    let mut router = Router::new();
    for (i, r) in routes.iter().enumerate() {
        let _ = router.insert(r, i);
    }
    router
}

// The time of one lookup, apart for the paths of routes with no parameter and with some
fn split(router: &Router<usize>, routes: &Vec<&str>, paths: &Vec<String>) {
    let mut sums = [0u64, 0u64];
    let mut counts = [0u64, 0u64];
    for (k, p) in paths.iter().enumerate() {
        let mut best = u64::MAX;
        for _ in 0..RUNS {
            let start = Instant::now();
            for _ in 0..50 {
                let _ = black_box(router.at(black_box(p)));
            }
            let took = start.elapsed().as_nanos() as u64 / 50;
            if took < best {
                best = took;
            }
        }
        let c = if routes[k].contains('{') { 1 } else { 0 };
        sums[c] += best;
        counts[c] += 1;
    }
    println!("split: {} static paths {} ns each, {} with parameters {} ns each", counts[0], sums[0] / counts[0], counts[1], sums[1] / counts[1]);
}

// The time of one lookup for paths made of n, 2n and 4n copies of one piece: a ratio near 2 for each doubling is
// linear growth.
fn growth() {
    let mut router = Router::new();
    for (i, r) in ["/files/{*rest}", "/{p}.png", "/a{p}", "/ab/{p}/x", "/ab/c"].iter().enumerate() {
        let _ = router.insert(r, i);
    }
    let shapes: [(&str, &str, &str); 3] = [("/files/", "ab/", ""), ("/", "a", ".png"), ("/ab/", "c/", "x")];
    for (front, piece, back) in shapes.iter() {
        let mut times = Vec::new();
        for n in [1000, 2000, 4000] {
            let mut path = String::from(*front);
            for _ in 0..n {
                path.push_str(piece);
            }
            path.push_str(back);
            let mut best = u64::MAX;
            for _ in 0..RUNS {
                let start = Instant::now();
                for _ in 0..20 {
                    let _ = black_box(router.at(black_box(&path)));
                }
                let took = start.elapsed().as_nanos() as u64 / 20;
                if took < best {
                    best = took;
                }
            }
            times.push(best);
        }
        println!("growth {}{}...{}: {} ns, {} ns, {} ns for 1000, 2000, 4000 pieces", front, piece, back, times[0], times[1], times[2]);
    }
}

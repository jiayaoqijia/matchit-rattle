// Copyright 2026 The matchit-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer: what `insert` gives
// for each route, and, where the two routers keep the same routes, what `at` gives for each path, before and after a
// `remove`. The first lines of tests/oracle say how to read it.

use matchit::{InsertError, Router};

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn number(&mut self) -> usize {
        while self.at < self.data.len() && (self.data[self.at] == b' ' || self.data[self.at] == b'\n') {
            self.at += 1;
        }
        let mut value: usize = 0;
        while self.at < self.data.len() && self.data[self.at] != b' ' && self.data[self.at] != b'\n' {
            value = value * 10 + (self.data[self.at] - b'0') as usize;
            self.at += 1;
        }
        value
    }

    fn text(&mut self) -> String {
        let n = self.number();
        let mut out = Vec::new();
        for _ in 0..n {
            out.push(self.number() as u8);
        }
        String::from_utf8(out).unwrap()
    }
}

struct Tally {
    passed: usize,
    failed: usize,
}

impl Tally {
    fn check(&mut self, ok: bool, what: &str, case: usize) {
        if ok {
            self.passed += 1;
        } else {
            self.failed += 1;
            if self.failed < 20 {
                println!("wrong: {} in case {}", what, case);
            }
        }
    }
}

fn verdict(result: &Result<(), InsertError>) -> usize {
    match result {
        Ok(()) => 0,
        Err(InsertError::Conflict { .. }) => 1,
        Err(InsertError::InvalidParamSegment) => 2,
        Err(InsertError::InvalidParam) => 3,
        Err(InsertError::InvalidCatchAll) => 4,
    }
}

// Reads the crate's answer for a path and compares ours.
fn compare(r: &mut Reader, router: &Router<usize>, path: &str, t: &mut Tally, case: usize, keep: bool) {
    let want = r.number();
    let mut params: Vec<(String, usize, usize)> = Vec::new();
    if want > 0 {
        let k = r.number();
        for _ in 0..k {
            let name = r.text();
            let a = r.number();
            let b = r.number();
            params.push((name, a, b));
        }
    }
    if !keep {
        return;
    }
    match router.at(path) {
        Err(_) => t.check(want == 0, "at", case),
        Ok(m) => {
            let mut same = want == 1 + *m.value && m.params.len() == params.len();
            if same {
                let found = m.params.found();
                for (i, (name, a, b)) in params.iter().enumerate() {
                    let f = &found[i];
                    same = same && f.0.as_slice() == name.as_bytes() && f.1 == *a && f.2 == *b;
                    // `get` gives the value of the first parameter with the name.
                    let mut first = i;
                    for j in 0..i {
                        if params[j].0 == *name && first == i {
                            first = j;
                        }
                    }
                    let text = path.get(params[first].1..params[first].2);
                    same = same && text.is_some() && m.params.get(name) == text;
                    same = same && m.params.get_bytes(name) == path.as_bytes().get(params[first].1..params[first].2);
                }
                // `iter` gives each name and the bytes of its value, in order.
                let mut k = 0;
                for (name, value) in m.params.iter() {
                    same = same && k < params.len() && name == params[k].0.as_bytes()
                        && Some(value) == path.as_bytes().get(params[k].1..params[k].2);
                    k += 1;
                }
                same = same && k == params.len() && m.params.len() == params.len();
            }
            t.check(same, "at", case);
        }
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(p) => p,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(d) => d,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut r = Reader { data: &data, at: 0 };
    let mut t = Tally { passed: 0, failed: 0 };
    let mut inserts = Tally { passed: 0, failed: 0 };
    let mut other_reason = 0;
    let mut case = 0;
    let mut compared = 0;
    loop {
        let n = r.number();
        if r.at >= data.len() {
            break;
        }
        let mut router: Router<usize> = Router::new();
        let mut keep = true;
        for i in 0..n {
            let route = r.text();
            let want = r.number();
            let got = verdict(&router.insert(&route, i));
            if (got == 0) == (want == 0) {
                inserts.passed += 1;
                if got != want {
                    other_reason += 1;
                }
            } else {
                inserts.failed += 1;
                keep = false;
            }
        }
        if keep {
            compared += 1;
        }
        let m = r.number();
        let mut paths = Vec::new();
        for _ in 0..m {
            let p = r.text();
            compare(&mut r, &router, &p, &mut t, case, keep);
            paths.push(p);
        }
        if r.number() == 1 {
            let gone = r.text();
            let want = r.number();
            let got = match router.remove(&gone) {
                Some(v) => 1 + v,
                None => 0,
            };
            if keep {
                t.check(got == want, "remove", case);
            }
        }
        for p in &paths {
            compare(&mut r, &router, p, &mut t, case, keep);
        }
        case += 1;
    }
    println!(
        "vector_test: {} cases; insert: {} routes kept or refused alike ({} refused for another reason), {} not; \
         {} cases with the same routes: {} answers of at and remove passed, {} failed",
        case, inserts.passed, other_reason, inserts.failed, compared, t.passed, t.failed
    );
    if t.failed > 0 {
        std::process::exit(1);
    }
}

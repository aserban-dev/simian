//! Story 3-3 AC-2 (FR-31.AC-1, ADR 0030): only `domain::currency` may multiply by a
//! rate. Scans every `crates/*/src/**/*.rs` outside `crates/domain/src/currency/` and
//! fails on a multiplication (`*`, `*=`, `mul`, `checked_mul`, `saturating_mul`,
//! `wrapping_mul`) whose operand names a `rate`/`rates` word segment.

use std::path::{Path, PathBuf};

const MUL_METHODS: [&str; 4] = ["mul", "checked_mul", "saturating_mul", "wrapping_mul"];

/// The line with string literal contents blanked and any `//` comment removed.
fn code_only(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    let mut in_str = false;
    while let Some(c) = chars.next() {
        if in_str {
            match c {
                '\\' => {
                    chars.next();
                    out.push_str("  ");
                }
                '"' => {
                    in_str = false;
                    out.push('"');
                }
                _ => out.push(' '),
            }
        } else if c == '"' {
            in_str = true;
            out.push('"');
        } else if c == '/' && chars.peek() == Some(&'/') {
            break;
        } else {
            out.push(c);
        }
    }
    out
}

/// True when an identifier has a `rate` or `rates` word segment (snake or camel case).
fn names_rate(text: &str) -> bool {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut prev_lower = false;
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            if c.is_ascii_uppercase() && prev_lower {
                words.push(std::mem::take(&mut word));
            }
            prev_lower = c.is_ascii_lowercase() || c.is_ascii_digit();
            word.push(c.to_ascii_lowercase());
        } else {
            words.push(std::mem::take(&mut word));
            prev_lower = false;
        }
    }
    words.push(word);
    words.iter().any(|w| w == "rate" || w == "rates")
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The operand that ends just before `end`: a path/field chain, or a bracketed group
/// with the chain before it.
fn left_operand(b: &[u8], end: usize) -> &str {
    let mut i = end;
    while i > 0 && b[i - 1] == b' ' {
        i -= 1;
    }
    let stop = i;
    loop {
        if i > 0 && matches!(b[i - 1], b')' | b']') {
            let mut depth = 0;
            while i > 0 {
                i -= 1;
                match b[i] {
                    b')' | b']' => depth += 1,
                    b'(' | b'[' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
        }
        let before = i;
        while i > 0 && (is_ident(b[i - 1]) || matches!(b[i - 1], b'.' | b':')) {
            i -= 1;
        }
        if i == before || !(i > 0 && matches!(b[i - 1], b')' | b']')) {
            break;
        }
    }
    std::str::from_utf8(&b[i..stop]).unwrap_or("")
}

/// The operand that starts at `start`: unary prefixes, then a chain or bracketed group.
fn right_operand(b: &[u8], start: usize) -> &str {
    let mut i = start;
    while i < b.len() && matches!(b[i], b' ' | b'&' | b'-' | b'*' | b'!') {
        i += 1;
    }
    let begin = i;
    loop {
        while i < b.len() && (is_ident(b[i]) || matches!(b[i], b'.' | b':')) {
            i += 1;
        }
        if i < b.len() && matches!(b[i], b'(' | b'[') {
            let mut depth = 0;
            while i < b.len() {
                match b[i] {
                    b'(' | b'[' => depth += 1,
                    b')' | b']' => {
                        depth -= 1;
                        if depth == 0 {
                            i += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            continue;
        }
        break;
    }
    std::str::from_utf8(&b[begin..i]).unwrap_or("")
}

/// True when the line multiplies by something named like a rate.
fn multiplies_by_rate(line: &str) -> bool {
    let code = code_only(line);
    let b = code.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        if c == b'*' {
            let mut p = i;
            while p > 0 && b[p - 1] == b' ' {
                p -= 1;
            }
            let binary = p > 0 && (is_ident(b[p - 1]) || matches!(b[p - 1], b')' | b']'));
            if !binary {
                continue;
            }
            let next = if b.get(i + 1) == Some(&b'=') {
                i + 2
            } else {
                i + 1
            };
            if names_rate(left_operand(b, i)) || names_rate(right_operand(b, next)) {
                return true;
            }
        }
    }
    for method in MUL_METHODS {
        let needle = format!(".{method}(");
        let mut from = 0;
        while let Some(pos) = code[from..].find(&needle) {
            let at = from + pos;
            let arg_start = at + needle.len() - 1;
            if names_rate(left_operand(b, at)) || names_rate(right_operand(b, arg_start)) {
                return true;
            }
            from = at + needle.len();
        }
    }
    false
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("readable dir") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// `file:line` of every rate multiplication outside `domain/src/currency/`.
fn violations() -> Vec<String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let allowed = crates.join("domain").join("src").join("currency");
    let mut files = Vec::new();
    for entry in std::fs::read_dir(&crates).expect("crates dir") {
        let src = entry.expect("crate").path().join("src");
        if src.is_dir() {
            rust_files(&src, &mut files);
        }
    }
    files.retain(|f| !f.starts_with(&allowed));
    assert!(files.len() > 5, "scanned the workspace sources");
    let mut found = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).expect("utf-8 source");
        for (n, line) in text.lines().enumerate() {
            if multiplies_by_rate(line) {
                let shown = file.strip_prefix(&crates).unwrap_or(file).display();
                found.push(format!("crates/{shown}:{}", n + 1));
            }
        }
    }
    found
}

#[test]
fn ac2_no_rate_multiplication_outside_domain_currency() {
    let found = violations();
    assert!(
        found.is_empty(),
        "only domain::currency may multiply by a rate (FR-31.AC-1): {found:?}"
    );
}

#[test]
fn ac2_detector_flags_rate_multiplication() {
    for line in [
        "let p = price * rate_ppm;",
        "let p = x.checked_mul(rate.rate_ppm);",
        "total *= rates[1];",
        "let p = i128::from(price) * i128::from(r.rate_ppm);",
        "let p = usdRate * 2;",
        "let p = (price + 1) * RATE_PPM;",
        "let p = self.rate().rate_ppm * price;",
        "let p = price.wrapping_mul(exchange_rate);",
        "let p = rate.saturating_mul(price);",
    ] {
        assert!(multiplies_by_rate(line), "should flag: {line}");
    }
}

#[test]
fn ac2_detector_ignores_other_code() {
    for line in [
        "let g = generate(x) * 2;",
        "let r = rating * 2;",
        "use crate::foo::*;",
        "let v = *rate_ppm;",
        "let r = rate_ppm + price;",
        "let s = \"price * rate\";",
        "let a = price * 2; // times rate_ppm",
        "migrate(pool) * crate_count;",
        "let e = items.iter().enumerate();",
        "fn f(p: *const u8) {}",
    ] {
        assert!(!multiplies_by_rate(line), "should ignore: {line}");
    }
}

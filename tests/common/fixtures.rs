//! The corpus-and-allow-list fixtures of the MIPS suites (`tests/mips*/`).
//!
//! A suite is a few `corpus_<topic>.txt` files and one `allow.txt`, written by
//! `tools/mips_fixtures/merge.py` (see its documentation for the formats).  For one
//! configuration (a tag) [`run_config`] checks, against LLVM and this assembler:
//!
//! * the lines marked as kept assemble to the same bytes (one batch, so one `llc` run);
//! * every other line of the corpus is rejected by this assembler unless the allow-list
//!   names it, and LLVM is asked about a sample of them;
//! * every allow-list entry still holds: `reject` (LLVM accepts, this assembler errors),
//!   `differ` (both assemble, bytes differ) and `accept` (this assembler accepts, LLVM errors).
//!
//! Failures name the configuration and the line, with both byte strings where there are any.

use std::collections::HashSet;

/// How one configuration assembles a source file with each assembler.
pub struct Env<'a> {
    /// `mips32r2 micromips` and the like, for messages.
    pub label: String,
    /// Lines placed before the candidate lines (`.set micromips\n`), or empty.
    pub header: &'a str,
    /// Labels the lines may refer to, placed after them.
    pub footer: &'a str,
    /// `.word` markers can sit at any halfword boundary (microMIPS).
    pub halfword: bool,
    /// This assembler: the linked text bytes, or the error message.
    pub ours: &'a dyn Fn(&str) -> Result<Vec<u8>, String>,
    /// LLVM: the linked text bytes, or `None` if it rejects the source.
    pub llc: &'a dyn Fn(&str) -> Option<Vec<u8>>,
}

/// One `corpus_*.txt`: lines with the set of configurations that keep them.
struct Corpus {
    tags: Vec<String>,
    lines: Vec<(u64, String)>,
}

impl Corpus {
    fn parse(text: &str) -> Corpus {
        let mut tags = Vec::new();
        let mut lines = Vec::new();
        for l in text.lines() {
            if let Some(rest) = l.strip_prefix("#configs") {
                tags = rest.split_whitespace().map(String::from).collect();
            } else if let Some((mask, line)) = l.split_once('\t') {
                let mask = u64::from_str_radix(mask, 16).expect("bad mask in a corpus file");
                lines.push((mask, line.to_string()));
            }
        }
        Corpus { tags, lines }
    }

    fn bit(&self, tag: &str) -> Option<u64> {
        self.tags.iter().position(|t| t == tag).map(|i| 1 << i)
    }

    fn kept(&self, bit: u64) -> Vec<&str> {
        self.lines
            .iter()
            .filter(|(m, _)| m & bit != 0)
            .map(|(_, l)| l.as_str())
            .collect()
    }
}

struct Entry {
    kind: String,
    reason: String,
    line: String,
}

/// The allow-list entries of `tag`; `@tag` entries are expanded.
fn allow_entries(text: &str, tag: &str, corpora: &[Corpus]) -> Vec<Entry> {
    let mut tags = Vec::new();
    let mut reasons = Vec::new();
    let mut raw = Vec::new();
    for l in text.lines() {
        if let Some(rest) = l.strip_prefix("#configs") {
            tags = rest.split_whitespace().map(String::from).collect();
        } else if let Some(rest) = l.strip_prefix("#reason\t") {
            let (n, text) = rest.split_once('\t').expect("bad #reason line");
            let n: usize = n.parse().expect("bad reason number");
            if reasons.len() <= n {
                reasons.resize(n + 1, String::new());
            }
            reasons[n] = text.to_string();
        } else if !l.is_empty() {
            let mut p = l.splitn(4, '\t');
            let (kind, n, mask, line) = (p.next(), p.next(), p.next(), p.next());
            let (Some(kind), Some(n), Some(mask), Some(line)) = (kind, n, mask, line) else {
                panic!("bad allow-list entry `{l}`");
            };
            raw.push((kind, n.parse::<usize>().expect("bad reason"), mask, line));
        }
    }
    let Some(bit) = tags.iter().position(|t| t == tag).map(|i| 1u64 << i) else {
        return Vec::new();
    };
    let mine: Vec<_> = raw
        .into_iter()
        .filter(|(_, _, m, _)| u64::from_str_radix(m, 16).expect("bad mask") & bit != 0)
        .collect();
    let explicit: HashSet<&str> = mine
        .iter()
        .filter(|e| !e.3.starts_with('@'))
        .map(|e| e.3)
        .collect();
    let mut out = Vec::new();
    for (kind, n, _, line) in &mine {
        let entry = |line: &str| Entry {
            kind: kind.to_string(),
            reason: reasons[*n].clone(),
            line: line.to_string(),
        };
        if let Some(reference) = line.strip_prefix('@') {
            let corpus = corpora
                .iter()
                .find(|c| c.bit(reference).is_some())
                .unwrap_or_else(|| panic!("allow-list refers to the unknown config `{reference}`"));
            let rbit = corpus.bit(reference).unwrap_or(0);
            out.extend(
                corpus
                    .kept(rbit)
                    .into_iter()
                    .filter(|l| !explicit.contains(l))
                    .map(entry),
            );
        } else {
            out.push(entry(line));
        }
    }
    out
}

/// Split linked bytes at the marker words; `halfword` lets a marker start on any halfword.
fn split_at_markers(bytes: &[u8], marker: &[u8], halfword: bool) -> Vec<Vec<u8>> {
    let step = if halfword { 2 } else { 4 };
    let mut out = vec![Vec::new()];
    let (mut start, mut at) = (0, 0);
    while at + 4 <= bytes.len() {
        if bytes[at..at + 4] == *marker {
            if let Some(last) = out.last_mut() {
                last.extend_from_slice(&bytes[start..at]);
            }
            out.push(Vec::new());
            at += 4;
            start = at;
        } else {
            at += step;
        }
    }
    if let Some(last) = out.last_mut() {
        last.extend_from_slice(&bytes[start..]);
    }
    out
}

fn source(env: &Env, lines: &[&str]) -> String {
    let mut s = String::from(env.header);
    if !env.header.is_empty() && !env.header.ends_with('\n') {
        s.push('\n');
    }
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s.push_str(env.footer);
    s
}

/// The line of `lines` that covers `offset` in the output, found by assembling prefixes.
fn line_at(env: &Env, lines: &[&str], offset: usize) -> Option<usize> {
    let size = |n: usize| (env.ours)(&source(env, &lines[..n])).map(|b| b.len()).ok();
    let base = size(0)?;
    // The smallest prefix whose code reaches past `offset`.
    let (mut lo, mut hi) = (0, lines.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        match size(mid) {
            Some(s) if s - base > offset => hi = mid,
            Some(_) => lo = mid + 1,
            None => return None,
        }
    }
    (lo > 0 && lo <= lines.len()).then(|| lo - 1)
}

fn window(bytes: &[u8], at: usize) -> &[u8] {
    let from = at.saturating_sub(at % 2).saturating_sub(4);
    &bytes[from.min(bytes.len())..(at + 8).min(bytes.len())]
}

/// Check the lines kept in this configuration: identical bytes.
fn check_kept(env: &Env, lines: &[&str]) {
    if lines.is_empty() {
        return;
    }
    let src = source(env, lines);
    let ours = (env.ours)(&src).unwrap_or_else(|e| {
        // The first line that makes this assembler fail.
        let (mut lo, mut hi) = (1, lines.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            if (env.ours)(&source(env, &lines[..mid])).is_err() {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        panic!(
            "{}: this assembler rejects the line `{}`: {e}",
            env.label,
            lines[lo - 1]
        )
    });
    let Some(theirs) = (env.llc)(&src) else {
        // Find the first line LLVM rejects.
        let (mut lo, mut hi) = (1, lines.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            if (env.llc)(&source(env, &lines[..mid])).is_none() {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        panic!(
            "{}: LLVM rejects the kept line `{}`",
            env.label,
            lines[lo - 1]
        );
    };
    if ours != theirs && ours.len() != theirs.len() {
        // The first line after which the two outputs have different lengths.
        let lens = |n: usize| {
            let s = source(env, &lines[..n]);
            (
                (env.ours)(&s).map(|b| b.len()).ok(),
                (env.llc)(&s).map(|b| b.len()),
            )
        };
        let (mut lo, mut hi) = (1, lines.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            let (a, b) = lens(mid);
            if a != b {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        let (a, b) = lens(lo);
        if a != b {
            panic!(
                "{}: the output length differs from LLVM's from the line `{}` on \
                 (llc {b:?} bytes, ours {a:?} bytes)",
                env.label,
                lines[lo - 1]
            );
        }
    }
    if ours != theirs {
        let at = ours
            .iter()
            .zip(&theirs)
            .position(|(a, b)| a != b)
            .unwrap_or(ours.len().min(theirs.len()));
        let line = line_at(env, lines, at)
            .map(|n| format!("`{}`", lines[n]))
            .unwrap_or_else(|| "?".into());
        panic!(
            "{}: bytes differ at offset {at:#x}, line {line}: llc {:02x?}, ours {:02x?} \
             (lengths {} and {})",
            env.label,
            window(&theirs, at),
            window(&ours, at),
            theirs.len(),
            ours.len()
        );
    }
}

/// Run every check of one configuration.
pub fn run_config(tag: &str, env: &Env, corpus_texts: &[&str], allow_text: &str) {
    let corpora: Vec<Corpus> = corpus_texts.iter().map(|t| Corpus::parse(t)).collect();
    let mine: Vec<&Corpus> = corpora.iter().filter(|c| c.bit(tag).is_some()).collect();
    assert!(
        !mine.is_empty(),
        "{}: no corpus lists the configuration `{tag}`",
        env.label
    );
    let entries = allow_entries(allow_text, tag, &corpora);
    let allowed: HashSet<&str> = entries.iter().map(|e| e.line.as_str()).collect();

    for corpus in &mine {
        let bit = corpus.bit(tag).unwrap_or(0);
        check_kept(env, &corpus.kept(bit));
        // The remaining lines: LLVM rejects them and so must this assembler.
        let rest: Vec<&str> = corpus
            .lines
            .iter()
            .filter(|(m, l)| m & bit == 0 && !allowed.contains(l.as_str()))
            .map(|(_, l)| l.as_str())
            .collect();
        for &line in &rest {
            if let Ok(bytes) = (env.ours)(&source(env, &[line])) {
                panic!(
                    "{}: LLVM rejects `{line}` but this assembler accepts it ({bytes:02x?})",
                    env.label
                );
            }
        }
        let step = (rest.len() / 12).max(1);
        for &line in rest.iter().step_by(step) {
            assert!(
                (env.llc)(&source(env, &[line])).is_none(),
                "{}: expected LLVM to reject `{line}`",
                env.label
            );
        }
    }

    // The documented differences.
    let (mut llvm_accepts, mut differing) = (Vec::new(), Vec::new());
    for e in &entries {
        let result = (env.ours)(&source(env, &[e.line.as_str()]));
        match e.kind.as_str() {
            "reject" => {
                assert!(
                    result.is_err(),
                    "{}: `{}` is allow-listed as an error ({})",
                    env.label,
                    e.line,
                    e.reason
                );
                llvm_accepts.push(e.line.as_str());
            }
            "differ" => {
                assert!(
                    result.is_ok(),
                    "{}: `{}` should assemble ({})",
                    env.label,
                    e.line,
                    e.reason
                );
                llvm_accepts.push(e.line.as_str());
                differing.push(e.line.as_str());
            }
            "accept" => {
                assert!(
                    result.is_ok(),
                    "{}: `{}` should assemble ({})",
                    env.label,
                    e.line,
                    e.reason
                );
                assert!(
                    (env.llc)(&source(env, &[e.line.as_str()])).is_none(),
                    "{}: LLVM accepts `{}` ({})",
                    env.label,
                    e.line,
                    e.reason
                );
            }
            other => panic!("unknown allow-list kind `{other}`"),
        }
    }
    if !llvm_accepts.is_empty() {
        assert!(
            (env.llc)(&source(env, &llvm_accepts)).is_some(),
            "{}: LLVM rejects a line the allow-list says it accepts",
            env.label
        );
    }
    if !differing.is_empty() {
        // A marker word between the lines lets each be compared on its own, so a stale
        // entry cannot hide behind another line that still differs.
        let marker = ".word 0xdeadbeef";
        let mut body = Vec::new();
        for line in &differing {
            body.push(*line);
            body.push(marker);
        }
        let src = source(env, &body);
        let ours = (env.ours)(&src)
            .unwrap_or_else(|e| panic!("{}: the differing lines do not assemble: {e}", env.label));
        let theirs = (env.llc)(&src)
            .unwrap_or_else(|| panic!("{}: LLVM rejects a differing line", env.label));
        let marker_bytes = (env.ours)(&source(env, &[marker]))
            .map(|b| b[..4].to_vec())
            .unwrap_or_default();
        let (ours, theirs) = (
            split_at_markers(&ours, &marker_bytes, env.halfword),
            split_at_markers(&theirs, &marker_bytes, env.halfword),
        );
        for (n, line) in differing.iter().enumerate() {
            assert_ne!(
                ours.get(n),
                theirs.get(n),
                "{}: the `differ` entry `{line}` now matches LLVM",
                env.label
            );
        }
    }
}

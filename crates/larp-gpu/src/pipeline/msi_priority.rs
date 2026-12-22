//! Bounded, optional startup priority hints. They never change pipeline keys or memory admission.
use std::collections::{BTreeMap, VecDeque};
use std::io::Read;
use std::path::Path;

const MAX_BYTES: usize = 64 * 1024;
const MAX_ENTRIES: usize = 256;
pub(super) const FILE: &str = "msi-pipeline-priority.txt";

#[derive(Default)]
pub(super) struct Priorities(BTreeMap<u128, u64>);

impl Priorities {
    pub(super) fn len(&self) -> usize { self.0.len() }

    pub(super) fn load(dir: Option<&Path>) -> Self {
        let Some(dir) = dir else { return Self::default() };
        let Ok(file) = std::fs::File::open(dir.join(FILE)) else { return Self::default() };
        let mut bytes = Vec::new();
        if file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes).is_err() {
            return Self::default();
        }
        Self::parse(&bytes)
    }

    fn parse(bytes: &[u8]) -> Self {
        if bytes.len() > MAX_BYTES { return Self::default(); }
        let Ok(text) = std::str::from_utf8(bytes) else { return Self::default() };
        let mut scores = BTreeMap::<u128, u64>::new();
        for line in text.lines() {
            let mut fields = line.split_whitespace();
            let (Some(key), Some(cost), None) = (fields.next(), fields.next(), fields.next()) else { continue };
            if key.len() != 32 || !key.bytes().all(|b| b.is_ascii_hexdigit()) { continue; }
            let (Ok(key), Ok(cost)) = (u128::from_str_radix(key, 16), cost.parse::<u64>()) else { continue };
            if cost != 0 { scores.entry(key).and_modify(|old| *old = (*old).max(cost)).or_insert(cost); }
        }
        let mut scores: Vec<_> = scores.into_iter().collect();
        scores.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        Self(scores.into_iter().take(MAX_ENTRIES).collect())
    }

    pub(super) fn score(&self, key: &str) -> u64 {
        u128::from_str_radix(key, 16).ok().and_then(|k| self.0.get(&k).copied()).unwrap_or(0)
    }
}

pub(super) fn insertion_index<T>(lane: &VecDeque<T>, score: u64, get: impl Fn(&T) -> u64) -> usize {
    if score == 0 { return lane.len(); }
    // Only sorted inserts and order-preserving removals touch this lane.
    lane.partition_point(|other| get(other) >= score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn costly_known_pipelines_precede_ordinary_preloads_with_stable_ties() {
        let lane = VecDeque::from([90, 40, 40, 0, 0]);
        assert_eq!(insertion_index(&lane, 100, |s| *s), 0);
        assert_eq!(insertion_index(&lane, 40, |s| *s), 3);
        assert_eq!(insertion_index(&lane, 0, |s| *s), 5);
        assert_eq!(insertion_index(&lane, 5, |s| *s), 3);
    }

    #[test]
    fn msi_wrapped_lane_matches_linear_search() {
        let mut q = VecDeque::with_capacity(32);
        q.extend((0..32).rev());
        q.drain(..19);
        q.extend([0; 17]);
        for score in 0..36 {
            let old = q.iter().position(|&v| v < score).unwrap_or(q.len());
            assert_eq!(insertion_index(&q, score, |v| *v), old);
        }
    }

    #[test]
    fn hints_are_bounded_and_duplicates_keep_largest_cost() {
        let mut input = String::new();
        for i in 1..=300u128 { input.push_str(&format!("{i:032x} {i}\n")); }
        input.push_str(&format!("{:032x} 9999\n", 1));
        input.push_str("invalid 999999\n00000000000000000000000000000000 0\n");
        let hints = Priorities::parse(input.as_bytes());
        assert_eq!(hints.0.len(), MAX_ENTRIES);
        assert_eq!(hints.score(&format!("{:032x}", 1)), 9999);
        assert_eq!(hints.score(&format!("{:032x}", 2)), 0);
        assert_eq!(hints.score(&format!("{:032x}", 300)), 300);
        assert_eq!(hints.score("not-a-key"), 0);
    }

    #[test]
    fn oversized_or_invalid_files_cannot_change_priority() {
        assert!(Priorities::parse(&vec![b'a'; MAX_BYTES + 1]).0.is_empty());
        assert!(Priorities::parse(&[0xff]).0.is_empty());
        assert!(Priorities::load(None).0.is_empty());
    }

    #[test]
    fn rank_does_not_drop_or_duplicate_any_job() {
        let mut lane = VecDeque::new();
        for score in [0, 40, 0, 90, 40] {
            let at = insertion_index(&lane, score, |s| *s);
            lane.insert(at, score);
        }
        assert_eq!(lane, VecDeque::from([90, 40, 40, 0, 0]));
    }
}

#[cfg(test)]
mod msi_history_tests {
    use super::*;
    const LINE: &str = "pipeline: stall on draw/dispatch ms=57 made_here=true key=c3d4af3b94568402125952496aa9eb74 prior_draw=true tier=1 warmed=true\n";
    fn value(log: &str) -> u64 {
        Priorities::default().learn_v1(log.as_bytes()).score("c3d4af3b94568402125952496aa9eb74")
    }
    #[test]
    fn repeat_and_recent_are_stronger() {
        assert!(value(LINE) >= 57000);
        assert!(value(&LINE.repeat(2)) > value(LINE));
        assert!(value(&format!("{LINE}[launcher] Play finished\n[launcher] Play finished\n")) < value(LINE));
    }
    #[test]
    fn rejects_bad_or_irrelevant() {
        for bad in ["warmed=true","tier=1","prior_draw=true","ms=57","pipeline: stall","key="] {
            assert_eq!(value(&LINE.replace(bad,"bad")),0);
        }
        assert_eq!(value(&LINE.replace("57 ","49 ")),0);
        assert_eq!(value(LINE.trim()),0);
        assert_eq!(Priorities::default().learn_v1(&[255,10]).len(),0);
    }
    #[test]
    fn bounded_and_retains_seed() {
        let seed = Priorities::parse(b"ffffffffffffffffffffffffffffffff 777777");
        let log:String = (0..400).map(|i| LINE.replace("c3d4af3b94568402125952496aa9eb74",&format!("{i:032x}"))).collect();
        let p = seed.learn_v1(log.as_bytes());
        assert_eq!(p.len(),MAX_ENTRIES);
        assert_eq!(p.score("ffffffffffffffffffffffffffffffff"),777777);
    }
}

// V1 evidence format: reuse the launcher's persisted events. Never write from a draw
// worker. Read just the bounded tail once, accepting only complete records.
impl Priorities {
    pub(super) fn with_history(self, path: &Path) -> Self {
        use std::io::{Seek, SeekFrom};
        let read = || -> std::io::Result<Vec<u8>> {
            let mut f = std::fs::File::open(path)?;
            let end = f.metadata()?.len();
            let start = end.saturating_sub(4 * 1024 * 1024);
            f.seek(SeekFrom::Start(start))?;
            let mut bytes = Vec::new();
            f.take(end - start).read_to_end(&mut bytes)?;
            if start > 0 {
                let n = bytes.iter().position(|b| *b == b'\n').map_or(bytes.len(), |i| i+1);
                bytes.drain(..n);
            }
            Ok(bytes)
        };
        match read() {
            Ok(bytes) => self.learn_v1(&bytes),
            Err(_) => self,
        }
    }

    fn learn_v1(mut self, bytes: &[u8]) -> Self {
        let mut sessions = 0usize;
        let mut stats = BTreeMap::<u128,(u64,u64)>::new();
        for raw in bytes.rsplit(|c| *c == b'\n').skip(1) {
            if raw.len() > 2048 { continue; }
            let Ok(line) = std::str::from_utf8(raw) else { continue };
            if line.trim_end() == "[launcher] Play finished" {
                sessions += 1;
                if sessions > 8 { break; }
            }
            let Some((_, fields)) = line.split_once("pipeline: stall on draw/dispatch ") else { continue };
            let has = |value| fields.split_ascii_whitespace().any(|s| s == value);
            if !has("tier=1") || !has("prior_draw=true") || !has("warmed=true") { continue; }
            let get = |tag: &str| fields.split_ascii_whitespace().find_map(|s| s.strip_prefix(tag));
            let Some(key) = get("key=") else { continue };
            if key.len()!=32 || !key.bytes().all(|c| c.is_ascii_hexdigit()) { continue; }
            let Ok(key) = u128::from_str_radix(key,16) else { continue };
            let Some(ms @ 50..=10000) = get("ms=").and_then(|v| v.parse::<u64>().ok()) else { continue };
            if stats.len() >= 1024 && !stats.contains_key(&key) { continue; }
            // Same microsecond scale as the original hints. Decay older sessions,
            // cap outliers and use a bounded bonus for repeated stalls.
            let cost = ms.min(1000)*1000*4/(4+sessions.saturating_sub(1) as u64);
            let (peak,total) = stats.entry(key).or_default();
            *peak = (*peak).max(cost);
            *total = (*total + cost).min(4_000_000);
        }
        for (key,(peak,total)) in stats {
            let score = peak + (total - peak)/2;
            let old = self.0.entry(key).or_default();
            *old = (*old).max(score);
        }
        let mut ranked: Vec<_> = self.0.into_iter().collect();
        ranked.sort_unstable_by_key(|&(key,cost)| (std::cmp::Reverse(cost),key));
        Self(ranked.into_iter().take(MAX_ENTRIES).collect())
    }
}

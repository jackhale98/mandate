//! Hostile and huge save files (M6 note 15, the security pass): a file a
//! player imports may be corrupt, or written by someone who means harm and
//! who can compute the payload hash. Every such file must be refused with an
//! error, quickly, without a panic and without spending memory it only
//! claims to need. The web import also loads it in a throwaway worker with a
//! timeout (`web/src/persistence/runFile.ts`); these tests hold the engine's
//! own line.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use mandate_content::{bundle::read_dir_sources, load};
use mandate_core::hash::StableHash;
use mandate_save::*;
use mandate_sim::{Command, Engine};
use mandate_worldgen::{WorldConfig, WorldSize, generate};
use serde_json::Value;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::Arc;

fn content() -> Arc<mandate_content::ContentBundle> {
    let src =
        read_dir_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
    Arc::new(load(&src).unwrap().0)
}

fn req() -> SaveRequest {
    SaveRequest {
        run_id: "00112233445566778899aabbccddeeff".into(),
        revision: 1,
        parent_revision: None,
        device_id: "test-device".into(),
        saved_at: "2026-01-01T00:00:00Z".into(),
        protocol_version: 1,
        run_mode: RunMode::Story,
    }
}

/// A real save of the current format: a small world, a few turns in.
fn real_save(c: &Arc<mandate_content::ContentBundle>) -> Vec<u8> {
    let mut e = generate(
        &WorldConfig {
            seed: 7,
            size: WorldSize::Small,
            scenario: None,
        },
        c.clone(),
    )
    .unwrap();
    for _ in 0..3 {
        e.apply(Command::EndTurn).unwrap();
    }
    encode(e.state(), &req()).unwrap().0
}

fn parts(bytes: &[u8]) -> (u16, SaveMeta, Vec<u8>) {
    let meta = read_meta(bytes).unwrap();
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    let meta_len = u32::from_le_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]) as usize;
    let payload = miniz_oxide::inflate::decompress_to_vec(&bytes[10 + meta_len..]).unwrap();
    (version, meta, payload)
}

/// A file as a hostile author would write it: any payload, with the hash
/// that payload has, so the integrity check passes.
fn forge(version: u16, meta: &SaveMeta, payload: &[u8], compressed: Option<Vec<u8>>) -> Vec<u8> {
    let mut meta = meta.clone();
    meta.format_version = version;
    meta.payload_hash = StableHash::of_bytes(payload).hex();
    let meta_json = serde_json::to_vec(&meta).unwrap();
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&(meta_json.len() as u32).to_le_bytes());
    out.extend_from_slice(&meta_json);
    out.extend_from_slice(
        &compressed.unwrap_or_else(|| miniz_oxide::deflate::compress_to_vec(payload, 1)),
    );
    out
}

/// Decode without letting a panic escape: `Err` names the panic.
fn decode_caught(bytes: &[u8]) -> Result<Result<(), SaveError>, String> {
    catch_unwind(AssertUnwindSafe(|| decode_with_log(bytes).map(|_| ()))).map_err(panic_text)
}

fn panic_text(p: Box<dyn std::any::Any + Send>) -> String {
    p.downcast_ref::<String>()
        .cloned()
        .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_else(|| "panic".into())
}

/// A small deterministic generator (xorshift64*): the cases are the same on
/// every run, so a failure can be reproduced from its index.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

#[test]
fn a_real_save_is_well_inside_every_limit() {
    let c = content();
    let bytes = real_save(&c);
    let (_, _, payload) = parts(&bytes);
    let compressed = bytes.len() - 10;
    assert!(payload.len() <= inflate_limit(compressed));
    assert!(payload.len() / compressed < MAX_INFLATE_RATIO / 4);
    decode_with_log(&bytes).unwrap();
}

#[test]
fn metadata_longer_than_its_cap_is_refused_before_it_is_read() {
    for len in [MAX_META_BYTES as u32 + 1, u32::MAX] {
        let mut f = MAGIC.to_vec();
        f.extend_from_slice(&SAVE_FORMAT_VERSION.to_le_bytes());
        f.extend_from_slice(&len.to_le_bytes());
        f.extend(std::iter::repeat_n(b' ', MAX_META_BYTES + 16));
        assert!(
            matches!(read_meta(&f), Err(SaveError::TooLarge(_))),
            "{len}"
        );
        assert!(matches!(decode(&f), Err(SaveError::TooLarge(_))), "{len}");
        // The text reads as a corrupted file in the web import.
        assert!(decode(&f).unwrap_err().to_string().contains("malformed"));
    }
}

#[test]
fn a_decompression_bomb_stops_at_its_limit() {
    let c = content();
    let (_, meta, _) = parts(&real_save(&c));
    // 16 MiB of spaces deflate to about 16 KB: a 1000-to-1 bomb. The payload
    // hash is right, so only the ratio guard stands in its way.
    let bomb = vec![b' '; 16 * 1024 * 1024];
    let compressed = miniz_oxide::deflate::compress_to_vec(&bomb, 6);
    assert!(compressed.len() * MAX_INFLATE_RATIO < bomb.len());
    let f = forge(SAVE_FORMAT_VERSION, &meta, &bomb, Some(compressed.clone()));
    match decode(&f) {
        Err(SaveError::TooLarge(m)) => assert!(m.contains("inflate past"), "{m}"),
        other => panic!("a bomb was not refused: {other:?}"),
    }
    // What it may cost: the ratio guard, at least 1 MiB, never more than
    // the absolute cap however big the file.
    assert_eq!(inflate_limit(compressed.len()), MIN_RATIO_CHECKED_BYTES);
    assert_eq!(inflate_limit(10), MIN_RATIO_CHECKED_BYTES);
    assert_eq!(inflate_limit(1 << 20), 32 << 20);
    assert_eq!(inflate_limit(40 << 20), MAX_PAYLOAD_BYTES);
    assert_eq!(inflate_limit(usize::MAX), MAX_PAYLOAD_BYTES);
}

#[test]
fn deeply_nested_json_is_refused_without_overflowing_the_stack() {
    let c = content();
    let (_, meta, _) = parts(&real_save(&c));
    let depth = 200_000;
    let mut text = String::with_capacity(depth * 2 + 32);
    // Under a key nobody reads: the current format skips it (serde_json
    // skips without recursing, then misses the state), an older one parses
    // it into a `Value` before the migrations (serde_json stops at a depth of
    // 128).
    text.push_str(r#"{"unread":"#);
    text.extend(std::iter::repeat_n('[', depth));
    text.extend(std::iter::repeat_n(']', depth));
    text.push('}');
    for (version, says) in [
        (SAVE_FORMAT_VERSION, "missing field `state`"),
        (27, "recursion"),
    ] {
        let f = forge(version, &meta, text.as_bytes(), None);
        match decode_caught(&f) {
            Ok(Err(SaveError::Data(m))) => assert!(m.contains(says), "v{version}: {m}"),
            other => panic!("v{version}: {other:?}"),
        }
    }
    // And where the state itself is read: the nesting meets a type first.
    let mut text = String::from(r#"{"state":{"meta":"#);
    text.extend(std::iter::repeat_n('[', depth));
    text.extend(std::iter::repeat_n(']', depth));
    text.push_str("}}");
    let f = forge(SAVE_FORMAT_VERSION, &meta, text.as_bytes(), None);
    assert!(matches!(decode_caught(&f), Ok(Err(SaveError::Data(_)))));
}

#[test]
fn out_of_range_numbers_strings_and_arrays_are_refused() {
    let c = content();
    let (version, meta, payload) = parts(&real_save(&c));
    let value: Value = serde_json::from_slice(&payload).unwrap();
    let mut marked = value.clone();
    marked["state"]["calendar"]["turn"] = Value::String("@@HERE@@".into());
    let marked = marked.to_string();
    let huge_array = format!("[{}0]", "0,".repeat(1_000_000));
    let huge_string = format!("\"{}\"", "x".repeat(4 * 1024 * 1024));
    for (what, raw) in [
        ("an exponent past f64", "1e999999"),
        ("an integer past u64", "184467440737095516160000"),
        ("a negative count", "-1"),
        ("a fraction for a count", "0.5"),
        ("a million-element array for a number", huge_array.as_str()),
        ("a 4 MiB string for a number", huge_string.as_str()),
    ] {
        let text = marked.replace("\"@@HERE@@\"", raw);
        let f = forge(version, &meta, text.as_bytes(), None);
        match decode_caught(&f) {
            Ok(Err(SaveError::Data(_))) => {}
            other => panic!("{what}: {other:?}"),
        }
    }
}

#[test]
fn truncated_flipped_and_random_bytes_never_panic() {
    let c = content();
    let good = real_save(&c);
    let mut rng = Rng(0x005e_ed0f_ba5e);
    let mut refused = 0;
    for case in 0..300 {
        let mut f = good.clone();
        match case % 3 {
            0 => f.truncate(rng.below(f.len())),
            1 => {
                for _ in 0..=rng.below(8) {
                    let i = rng.below(f.len());
                    f[i] ^= 1 << rng.below(8);
                }
            }
            _ => {
                let n = rng.below(4096);
                f = (0..n).map(|_| rng.next() as u8).collect();
                if case % 2 == 0 && f.len() >= 4 {
                    f[..4].copy_from_slice(MAGIC);
                }
            }
        }
        match decode_caught(&f) {
            Ok(Err(_)) => refused += 1,
            Ok(Ok(())) => {}
            Err(p) => panic!("case {case} panicked: {p}"),
        }
    }
    assert!(refused > 250, "only {refused} of 300 damaged files refused");
}

/// The `n`th node of `v` in document order, mutably.
fn nth_node<'a>(v: &'a mut Value, n: &mut usize) -> Option<&'a mut Value> {
    if *n == 0 {
        return Some(v);
    }
    *n -= 1;
    match v {
        Value::Array(a) => a.iter_mut().find_map(|x| nth_node(x, n)),
        Value::Object(o) => o.values_mut().find_map(|x| nth_node(x, n)),
        _ => None,
    }
}

fn count_nodes(v: &Value) -> usize {
    1 + match v {
        Value::Array(a) => a.iter().map(count_nodes).sum(),
        Value::Object(o) => o.values().map(count_nodes).sum(),
        _ => 0,
    }
}

/// One random edit to a payload: a node replaced by a value of another kind,
/// a key removed, an array cut short or doubled.
fn mutate(v: &mut Value, rng: &mut Rng) {
    let mut k = rng.below(count_nodes(v));
    let Some(node) = nth_node(v, &mut k) else {
        return;
    };
    match rng.below(12) {
        0 => *node = Value::Null,
        1 => *node = Value::from(u64::MAX),
        2 => *node = Value::from(-1),
        3 => *node = Value::from(1.5),
        4 => *node = Value::from("hostile"),
        5 => *node = Value::Array(vec![]),
        6 => *node = Value::Object(Default::default()),
        7 => *node = Value::Array(vec![node.clone()]),
        8 => *node = Value::Bool(true),
        9 => {
            if let Value::Object(o) = node
                && !o.is_empty()
            {
                let key = o.keys().nth(rng.below(o.len())).cloned().unwrap();
                o.remove(&key);
            }
        }
        10 => {
            if let Value::Array(a) = node {
                a.truncate(a.len() / 2);
            }
        }
        _ => {
            if let Value::Array(a) = node {
                let copy = a.clone();
                a.extend(copy);
            }
        }
    }
}

/// Mutated payloads with a correct hash, in the current format and in an
/// old one (which runs the migrations): decoding refuses or accepts each,
/// and never panics. A payload that decodes is then started as a game, as
/// the web import does; the engine may refuse it but must not panic.
#[test]
fn mutated_payloads_with_a_valid_hash_never_panic() {
    let c = content();
    let old =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/v27_town.mndt"))
            .unwrap();
    let mut rng = Rng(0x00c0_ffee);
    let mut outcomes = [0usize; 3]; // refused by decode, refused by the engine, loaded
    for (file, cases) in [(real_save(&c), 120), (old, 24)] {
        let (version, meta, payload) = parts(&file);
        let base: Value = serde_json::from_slice(&payload).unwrap();
        for case in 0..cases {
            let mut v = base.clone();
            for _ in 0..=rng.below(3) {
                mutate(&mut v, &mut rng);
            }
            let text = v.to_string();
            let f = forge(version, &meta, text.as_bytes(), None);
            let decoded = catch_unwind(AssertUnwindSafe(|| decode(&f))).unwrap_or_else(|p| {
                panic!("v{version} case {case}: decode panicked: {}", panic_text(p))
            });
            let Ok((state, _)) = decoded else {
                outcomes[0] += 1;
                continue;
            };
            let started = catch_unwind(AssertUnwindSafe(|| Engine::from_state(state, c.clone())))
                .unwrap_or_else(|p| {
                    panic!(
                        "v{version} case {case}: the engine panicked: {}",
                        panic_text(p)
                    )
                });
            outcomes[if started.is_ok() { 2 } else { 1 }] += 1;
        }
    }
    eprintln!("refused by decode, refused by the engine, loaded: {outcomes:?}");
    assert!(outcomes[0] > 0 && outcomes[2] > 0, "{outcomes:?}");
}

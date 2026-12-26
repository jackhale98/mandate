//! Versioned run saves (DEC-044 rev. 2, DEC-052, TECH-009).
//!
//! File layout: `b"MNDT"` | format version (u16 LE) | meta length (u32 LE) |
//! meta JSON | DEFLATE-compressed payload JSON.
//!
//! The metadata can be read without decompressing the payload (save lists,
//! sync). The payload's BLAKE3 hash is stored in the metadata (integrity).
//! One format is read, the current one: any change to the serialized state
//! shape must bump `SAVE_FORMAT_VERSION` (enforced by the shape-fingerprint
//! test), and a save of any other version is refused by its number.

pub mod runlog;

use mandate_core::hash::StableHash;
use mandate_sim::State;
use serde::{Deserialize, Serialize};

pub use runlog::{DraftEntry, DraftLog, NewGameSetup, RunLog};

pub const MAGIC: &[u8; 4] = b"MNDT";
/// The format this build writes, and the only one it reads. Before release
/// no older format is carried forward (owner, 2026-12-26; DEC-044): a save
/// from another build is refused by its number, never half-read. Bump it
/// whenever a serialized struct or enum changes (`state_shape_matches_format_version`).
pub const SAVE_FORMAT_VERSION: u16 = 69;
/// Refuse to inflate payloads larger than this (corrupt or hostile files).
/// A save is read whole into memory, inflated and parsed, on a phone's WASM
/// heap, so the cap is a measured multiple of the largest real
/// save, not a round large number: SECURITY_REVIEW.md section 5 has the
/// figures.
pub const MAX_PAYLOAD_BYTES: usize = 64 * 1024 * 1024;
/// Refuse a payload that inflates more than this many times its compressed
/// size (a decompression bomb: zeros deflate about 1000 to 1). A real save
/// inflates about 5.2 times (every fixture, 2026-12-03). Below
/// `MIN_RATIO_CHECKED_BYTES` of output the ratio is not checked.
pub const MAX_INFLATE_RATIO: usize = 32;
/// Output up to which the inflate ratio is not checked (a tiny save is not
/// a bomb).
pub const MIN_RATIO_CHECKED_BYTES: usize = 1024 * 1024;
/// Refuse a metadata block longer than this (a real one is under 1 KiB).
pub const MAX_META_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunMode {
    Ironman,
    Story,
}

/// Sync-ready save metadata (DEC-052). Wall-clock fields are metadata only.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveMeta {
    pub format_version: u16,
    /// Random 128-bit run identifier, hex (outside simulation state).
    pub run_id: String,
    pub revision: u64,
    pub parent_revision: Option<u64>,
    pub device_id: String,
    /// ISO-8601 wall-clock time supplied by the client.
    pub saved_at: String,
    pub engine_version: String,
    pub content_hash: String,
    pub protocol_version: u32,
    pub run_mode: RunMode,
    pub seed: u64,
    /// Simulation day number at save time.
    pub sim_date: u32,
    pub turn: u32,
    /// Hex BLAKE3 hash of the uncompressed payload.
    pub payload_hash: String,
}

/// Client-supplied fields for a new save.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveRequest {
    pub run_id: String,
    pub revision: u64,
    pub parent_revision: Option<u64>,
    pub device_id: String,
    pub saved_at: String,
    pub protocol_version: u32,
    pub run_mode: RunMode,
}

#[derive(Serialize, Deserialize)]
struct Payload {
    state: State,
    /// The run log, outside the state: the state hash never covers it.
    #[serde(default)]
    log: Option<RunLog>,
}

#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("not a Mandate save file")]
    BadMagic,
    #[error("save file is truncated or malformed")]
    Malformed,
    #[error("save format v{0} is newer than this build supports (v{SAVE_FORMAT_VERSION})")]
    TooNew(u16),
    #[error(
        "save format v{0} is older than this build supports (v{SAVE_FORMAT_VERSION}): it was made by an earlier version of the game"
    )]
    TooOld(u16),
    #[error("save integrity check failed")]
    Integrity,
    #[error("save data error: {0}")]
    Data(String),
    /// Bigger than any real save may be (a corrupt or hostile file); refused
    /// before the memory is spent. The text says "malformed" so the web
    /// import reads it as a corrupted file.
    #[error("save file is malformed: {0}")]
    TooLarge(String),
}

/// Encode a save file from the current state.
pub fn encode(state: &State, req: &SaveRequest) -> Result<(Vec<u8>, SaveMeta), SaveError> {
    encode_with_log(state, None, req)
}

/// Encode a save file from the current state and the run's log.
pub fn encode_with_log(
    state: &State,
    log: Option<&RunLog>,
    req: &SaveRequest,
) -> Result<(Vec<u8>, SaveMeta), SaveError> {
    let payload = serde_json::to_vec(&PayloadRef { state, log })
        .map_err(|e| SaveError::Data(e.to_string()))?;
    let meta = SaveMeta {
        format_version: SAVE_FORMAT_VERSION,
        run_id: req.run_id.clone(),
        revision: req.revision,
        parent_revision: req.parent_revision,
        device_id: req.device_id.clone(),
        saved_at: req.saved_at.clone(),
        engine_version: state.meta.engine_version.clone(),
        content_hash: state.meta.content_hash.clone(),
        protocol_version: req.protocol_version,
        run_mode: req.run_mode,
        seed: state.meta.seed,
        sim_date: state.calendar.date.0,
        turn: state.calendar.turn,
        payload_hash: StableHash::of_bytes(&payload).hex(),
    };
    let meta_json = serde_json::to_vec(&meta).map_err(|e| SaveError::Data(e.to_string()))?;
    let compressed = miniz_oxide::deflate::compress_to_vec(&payload, 6);
    let mut out = Vec::with_capacity(10 + meta_json.len() + compressed.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&SAVE_FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(&(meta_json.len() as u32).to_le_bytes());
    out.extend_from_slice(&meta_json);
    out.extend_from_slice(&compressed);
    Ok((out, meta))
}

#[derive(Serialize)]
struct PayloadRef<'a> {
    state: &'a State,
    log: Option<&'a RunLog>,
}

fn split(bytes: &[u8]) -> Result<(u16, &[u8], &[u8]), SaveError> {
    if bytes.len() < 10 {
        return Err(SaveError::Malformed);
    }
    if &bytes[..4] != MAGIC {
        return Err(SaveError::BadMagic);
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    let meta_len = u32::from_le_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]) as usize;
    if meta_len > MAX_META_BYTES {
        return Err(SaveError::TooLarge(format!(
            "its metadata is {meta_len} bytes (at most {MAX_META_BYTES})"
        )));
    }
    let meta_end = 10usize.checked_add(meta_len).ok_or(SaveError::Malformed)?;
    if meta_end > bytes.len() {
        return Err(SaveError::Malformed);
    }
    Ok((version, &bytes[10..meta_end], &bytes[meta_end..]))
}

/// Read only the metadata (cheap; used for save lists and sync).
pub fn read_meta(bytes: &[u8]) -> Result<SaveMeta, SaveError> {
    let (version, meta, _) = split(bytes)?;
    if version > SAVE_FORMAT_VERSION {
        return Err(SaveError::TooNew(version));
    }
    serde_json::from_slice(meta).map_err(|e| SaveError::Data(e.to_string()))
}

/// Decode and verify a save file of the current format.
pub fn decode(bytes: &[u8]) -> Result<(State, SaveMeta), SaveError> {
    decode_with_log(bytes).map(|(state, _, meta)| (state, meta))
}

/// `decode`, with the run's log (`None` when not kept).
pub fn decode_with_log(bytes: &[u8]) -> Result<(State, Option<RunLog>, SaveMeta), SaveError> {
    let meta = read_meta(bytes)?;
    let (version, _, compressed) = split(bytes)?;
    if version < SAVE_FORMAT_VERSION {
        return Err(SaveError::TooOld(version));
    }
    let payload = inflate(compressed)?;
    if StableHash::of_bytes(&payload).hex() != meta.payload_hash {
        return Err(SaveError::Integrity);
    }
    let text = std::str::from_utf8(&payload).map_err(|e| SaveError::Data(e.to_string()))?;
    // The state is read from text, never with `from_value`: the content is
    // parsed from text too, so the types the two share are compiled once
    // (the engine's download size, M6_CHECKLIST note 28).
    let p: Payload = serde_json::from_str(text).map_err(|e| SaveError::Data(e.to_string()))?;
    Ok((p.state, p.log, meta))
}

/// The payload's inflate limit: `MAX_PAYLOAD_BYTES`, and no more than
/// `MAX_INFLATE_RATIO` times the compressed size above
/// `MIN_RATIO_CHECKED_BYTES`.
pub fn inflate_limit(compressed_len: usize) -> usize {
    compressed_len
        .saturating_mul(MAX_INFLATE_RATIO)
        .clamp(MIN_RATIO_CHECKED_BYTES, MAX_PAYLOAD_BYTES)
}

/// Inflate a payload, stopping at its limit (`inflate_limit`): a bomb costs
/// at most the limit, never what it claims.
fn inflate(compressed: &[u8]) -> Result<Vec<u8>, SaveError> {
    use miniz_oxide::inflate::TINFLStatus;
    let limit = inflate_limit(compressed.len());
    miniz_oxide::inflate::decompress_to_vec_with_limit(compressed, limit).map_err(|e| {
        if e.status == TINFLStatus::HasMoreOutput {
            SaveError::TooLarge(format!(
                "its {} compressed bytes inflate past {limit} bytes",
                compressed.len()
            ))
        } else {
            SaveError::Malformed
        }
    })
}

/// Structural fingerprint of a JSON value: object keys and value kinds, with
/// array contents collapsed to their first element's shape.
pub fn shape_fingerprint(value: &serde_json::Value) -> String {
    fn walk(v: &serde_json::Value, out: &mut String) {
        match v {
            serde_json::Value::Null => out.push('n'),
            serde_json::Value::Bool(_) => out.push('b'),
            serde_json::Value::Number(_) => out.push('#'),
            serde_json::Value::String(_) => out.push('s'),
            serde_json::Value::Array(a) => {
                out.push('[');
                if let Some(first) = a.first() {
                    walk(first, out);
                }
                out.push(']');
            }
            serde_json::Value::Object(o) => {
                out.push('{');
                for (k, val) in o {
                    out.push_str(k);
                    out.push(':');
                    walk(val, out);
                    out.push(',');
                }
                out.push('}');
            }
        }
    }
    let mut s = String::new();
    walk(value, &mut s);
    StableHash::of_bytes(s.as_bytes()).short()
}

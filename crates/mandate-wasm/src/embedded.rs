//! The base content pack, stored deflated (`build.rs`) and inflated once when
//! the engine starts. Inflating gives back the very bytes of the files, so the
//! content, its hash and every outcome are those of the plain text
//! (`mandate_content::embedded`, which the tests use; `tests/embedded.rs` holds
//! the two equal). About 1 MB smaller to download raw (TEST_STRATEGY, "Engine
//! download size").

use mandate_content::Source;

include!(concat!(env!("OUT_DIR"), "/embedded_pack.rs"));

/// Every content file, in the order `mandate_content::embedded::sources` gives.
pub fn sources() -> Result<Vec<Source>, String> {
    let bytes = miniz_oxide::inflate::decompress_to_vec_with_limit(PACK, PACK_LEN)
        .map_err(|e| format!("embedded content: {e:?}"))?;
    if bytes.len() != PACK_LEN {
        return Err("embedded content: wrong length".into());
    }
    let text = String::from_utf8(bytes).map_err(|e| format!("embedded content: {e}"))?;
    let mut at = 0;
    let mut out = Vec::with_capacity(PACK_FILES.len());
    for (path, len) in PACK_FILES {
        let body = text
            .get(at..at + len)
            .ok_or("embedded content: bad file boundary")?;
        out.push(Source {
            path: (*path).to_string(),
            text: body.to_string(),
        });
        at += len;
    }
    Ok(out)
}

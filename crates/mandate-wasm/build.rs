//! Packs the base content (every `.jsonc` and `.ftl` under `content/`) into one
//! deflated blob for the shipped engine (`src/embedded.rs`). The text is about
//! 1.3 MB and deflates to about a fifth of that; the engine inflates it once at
//! start, back to the same bytes. The files and their order are those of
//! `mandate-content`'s `embedded` feature (its `build.rs`); a test holds the two
//! equal.
use std::path::{Path, PathBuf};

fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.filter_map(Result::ok).map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(root, &p, out);
        } else if matches!(
            p.extension().and_then(|x| x.to_str()),
            Some("jsonc" | "ftl")
        ) {
            let rel = p
                .strip_prefix(root)
                .unwrap_or(&p)
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, p));
        }
    }
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default());
    let root = manifest.join("../../content");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = Vec::new();
    walk(&root, &root, &mut files);
    let mut text = Vec::new();
    let mut code = String::from("const PACK_FILES: &[(&str, usize)] = &[\n");
    for (rel, path) in &files {
        println!("cargo:rerun-if-changed={}", path.display());
        let Ok(bytes) = std::fs::read(path) else {
            panic!("cannot read {}", path.display());
        };
        if std::str::from_utf8(&bytes).is_err() {
            panic!("{} is not UTF-8", path.display());
        }
        code.push_str(&format!("    ({rel:?}, {}),\n", bytes.len()));
        text.extend_from_slice(&bytes);
    }
    code.push_str("];\n");
    code.push_str(&format!("const PACK_LEN: usize = {};\n", text.len()));
    code.push_str(
        "static PACK: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/pack.deflate\"));\n",
    );
    let packed = miniz_oxide::deflate::compress_to_vec(&text, 10);
    let _ = std::fs::write(out_dir.join("pack.deflate"), packed);
    let _ = std::fs::write(out_dir.join("embedded_pack.rs"), code);
}

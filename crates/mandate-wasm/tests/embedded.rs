#![allow(clippy::unwrap_used)]
//! The engine's deflated content pack inflates to exactly the plain-text pack:
//! the same files, in the same order, byte for byte.

#[test]
fn deflated_pack_is_the_plain_pack() {
    let packed = mandate_wasm::embedded::sources().unwrap();
    let plain = mandate_content::embedded::sources();
    assert!(plain.len() > 50, "the pack has its files");
    assert_eq!(packed.len(), plain.len());
    for (a, b) in packed.iter().zip(&plain) {
        assert_eq!(a.path, b.path);
        assert!(a.text == b.text, "{} differs", a.path);
    }
}

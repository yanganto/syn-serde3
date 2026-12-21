// SPDX-License-Identifier: Apache-2.0 OR MIT

#![allow(clippy::needless_raw_string_hashes)]

use syn::Lit;

fn cstr_value(raw: &str) -> Vec<u8> {
    match syn::parse_str::<Lit>(raw).unwrap() {
        Lit::CStr(lit) => lit.value().into_bytes(),
        other => panic!("not a C-string literal: {other:?}"),
    }
}

/// The C-string literal is re-escaped when it goes through the adapter, so only
/// its value, not its original spelling, is preserved.
#[track_caller]
fn assert_cstr_roundtrip(raw: &str) {
    let actual: Lit = syn::parse_str(raw).unwrap();
    let json = syn_serde::json::to_string(&actual);
    let adapter: syn_serde::Lit = serde_json::from_str(&json).unwrap();
    let back = Lit::from(&adapter);
    match &back {
        Lit::CStr(lit) => assert_eq!(lit.value().into_bytes(), cstr_value(raw), "json: {json}"),
        other => panic!("not a C-string literal: {other:?}"),
    }
}

#[test]
fn test_lit_c_str() {
    assert_cstr_roundtrip(r#"c"""#);
    assert_cstr_roundtrip(r#"c"hello""#);
    assert_cstr_roundtrip(r#"c"tab\tnewline\nquote\"backslash\\""#);
    // `\xNN` may produce bytes that are not valid UTF-8.
    assert_cstr_roundtrip(r#"c"\x41\x80\xff""#);
    assert_cstr_roundtrip(r#"c"escaped \u{263A} and literal ☺ 😀""#);
    assert_cstr_roundtrip("c\"line \\\n    continuation\"");
    assert_cstr_roundtrip(r##"cr"raw \ is not an escape""##);
    assert_cstr_roundtrip(r###"cr#"raw "quoted""#"###);
}

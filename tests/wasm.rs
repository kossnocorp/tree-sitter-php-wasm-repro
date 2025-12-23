use wasm_bindgen_test::*;

#[wasm_bindgen_test]
fn test_parse() {
    let result = tree_sitter_php_wasm_repro::parse_php("<?php echo 'Hello, World!'; ?>");
    assert!(result.contains("echo"));
}

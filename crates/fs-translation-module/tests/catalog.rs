//! The catalog the crate carries is the sheet's catalog: one text with its languages inside, no second record per language.
use serde_json::Value;

fn catalog() -> Value {
    serde_json::from_str(fs_translation_module::CATALOG).expect("the catalog is JSON")
}

fn field<'a>(kind: &'a Value, name: &str) -> &'a Value {
    kind["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .find(|f| f["name"] == name)
        .expect("the field")
}

#[test]
fn the_catalog_names_the_module_the_text_kind_and_its_language_part() {
    let c = catalog();
    assert_eq!(c["module"], "translation");
    let kinds: Vec<&str> = c["kinds"]
        .as_array()
        .expect("kinds")
        .iter()
        .map(|k| k["kind"].as_str().expect("kind"))
        .collect();
    assert_eq!(kinds, ["shown-texts", "shown-languages"]);
}

#[test]
fn the_languages_are_parts_of_their_text_and_have_no_write_words_of_their_own() {
    let c = catalog();
    let kinds = c["kinds"].as_array().expect("kinds");
    assert!(kinds[1]["sets"].as_array().is_none_or(Vec::is_empty));
    let languages = field(&kinds[0], "languages");
    assert_eq!(languages["multiple"], true);
    assert_ne!(languages["read_only"], true, "update writes the languages");
}

#[test]
fn the_name_is_a_name_and_every_language_has_its_provenance() {
    let c = catalog();
    assert_eq!(field(&c["kinds"][0], "name")["basic"], "name");
    let provenance: Vec<&str> = field(&c["kinds"][1], "provenance")["choices"]
        .as_array()
        .expect("choices")
        .iter()
        .map(|v| v.as_str().expect("choice"))
        .collect();
    assert_eq!(provenance, ["package", "person", "community", "machine"]);
}

#[test]
fn the_crate_copy_is_the_generated_catalog() {
    let generated = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../catalog/commands.json"
    ))
    .expect("catalog/commands.json");
    assert_eq!(fs_translation_module::CATALOG, generated);
}

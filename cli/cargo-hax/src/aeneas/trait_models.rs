//! The `core` traits whose `CoreModels` structure leaves out some of the
//! trait's provided methods.
//!
//! Charon gives an impl of such a trait, in the crate or in a dependency,
//! every provided method the crate calls anywhere, and aeneas emits each one as a field the structure
//! lacks, which Lean rejects. [`MODELS`] declares the fields the structures do
//! have, in aeneas's `-external-names` format; with `-filter-trait-methods`,
//! aeneas then drops the other methods from the impls.
//!
//! Dropping a provided method the impl reuses changes nothing, but dropping an
//! override does: the model's provided methods would bypass it where std's
//! dispatch to it (`sum` goes through `fold`, `rev().fold` through `rfold`). [`dropped_overrides`] finds
//! those, so that hax rejects them instead. The impls of the sysroot crates
//! `core`, `alloc` and `std` are exempt: the library replaces them with its own.

use serde::Deserialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// The models, as passed to aeneas through `-external-names`.
pub(crate) const MODELS: &str = r#"{
  "trait_decls": [
    {
      "rust_pattern": "core::iter::traits::iterator::Iterator",
      "extract_name": "core.iter.traits.iterator.Iterator"
    },
    {
      "rust_pattern": "core::iter::traits::double_ended::DoubleEndedIterator",
      "extract_name": "core.iter.traits.double_ended.DoubleEndedIterator"
    }
  ],
  "trait_items": [
    {
      "trait": "core::iter::traits::iterator::Iterator",
      "kind": "type",
      "rust": "Item",
      "extract": "Item"
    },
    {
      "trait": "core::iter::traits::iterator::Iterator",
      "kind": "method",
      "rust": "next",
      "extract": "next"
    },
    {
      "trait": "core::iter::traits::double_ended::DoubleEndedIterator",
      "kind": "method",
      "rust": "next_back",
      "extract": "next_back"
    }
  ]
}
"#;

#[derive(Deserialize)]
struct Models {
    trait_decls: Vec<ModelDecl>,
    trait_items: Vec<ModelItem>,
}

#[derive(Deserialize)]
struct ModelDecl {
    rust_pattern: String,
}

#[derive(Deserialize)]
struct ModelItem {
    #[serde(rename = "trait")]
    trait_: String,
    kind: String,
    rust: Option<String>,
}

/// The method fields of each modelled trait, by Rust path.
fn modelled_methods() -> HashMap<String, HashSet<String>> {
    let models: Models = serde_json::from_str(MODELS).expect("invalid trait_models.json");
    let mut methods: HashMap<String, HashSet<String>> = models
        .trait_decls
        .into_iter()
        .map(|decl| (decl.rust_pattern, HashSet::new()))
        .collect();
    for item in models.trait_items {
        if item.kind == "method"
            && let (Some(fields), Some(name)) = (methods.get_mut(&item.trait_), item.rust)
        {
            fields.insert(name);
        }
    }
    methods
}

// The few parts of an LLBC file read here; serde skips the rest.
#[derive(Deserialize)]
struct Llbc {
    translated: Translated,
}

#[derive(Deserialize)]
struct Translated {
    files: Vec<Option<File>>,
    item_names: Vec<ItemName>,
    fun_decls: Vec<Option<Item>>,
    trait_decls: Vec<Option<Item>>,
    trait_impls: Vec<Option<TraitImpl>>,
}

#[derive(Deserialize)]
struct File {
    name: Value,
}

#[derive(Deserialize)]
struct ItemName {
    key: Value,
    value: Vec<Value>,
}

#[derive(Deserialize)]
struct ItemMeta {
    name: Vec<Value>,
    span: Value,
}

#[derive(Deserialize)]
struct Item {
    item_meta: ItemMeta,
}

#[derive(Deserialize)]
struct TraitImpl {
    item_meta: ItemMeta,
    impl_trait: Value,
}

fn path_to_string(path: &[Value]) -> String {
    path.iter()
        .map(|elem| match elem["Ident"][0].as_str() {
            Some(ident) => ident,
            None if elem.get("Impl").is_some() => "{impl}",
            None => "_",
        })
        .collect::<Vec<_>>()
        .join("::")
}

fn file_name<'a>(files: &'a [Option<File>], span: &Value) -> Option<&'a str> {
    let file = get(files, &span["Untagged"]["data"]["file_id"])?;
    file.name.as_object()?.values().next()?.as_str()
}

fn location(files: &[Option<File>], span: &Value) -> Option<String> {
    let name = file_name(files, span)?;
    Some(format!(
        "{name}:{}",
        span["Untagged"]["data"]["beg"]["line"].as_u64()?
    ))
}

fn get<'a, T>(items: &'a [Option<T>], id: &Value) -> Option<&'a T> {
    items.get(usize::try_from(id.as_u64()?).ok()?)?.as_ref()
}

/// The crates whose impls the `CoreModels` library replaces.
const MODELLED_CRATES: &[&str] = &["core", "alloc", "std"];

/// Whether `trait_impl` is from the sysroot crate `krate` names. A crate of
/// the same name elsewhere has its sources outside rustc's `/rustc/` prefix.
fn is_modelled(files: &[Option<File>], krate: &Value, trait_impl: &TraitImpl) -> bool {
    krate["Ident"][0]
        .as_str()
        .is_some_and(|krate| MODELLED_CRATES.contains(&krate))
        && file_name(files, &trait_impl.item_meta.span)
            .is_some_and(|name| name.starts_with("/rustc/"))
}

/// The overrides, in trait impls outside [`MODELLED_CRATES`], of provided
/// methods that [`MODELS`] leaves out, each as a message naming the method and
/// its source.
///
/// They are read off the item names, which list an impl's overrides even when
/// charon does not translate them, as for an impl from a dependency.
pub(crate) fn dropped_overrides(llbc: &str) -> serde_json::Result<Vec<String>> {
    let modelled = modelled_methods();
    let translated = serde_json::from_str::<Llbc>(llbc)?.translated;
    let mut found = Vec::new();
    for ItemName { key, value: path } in &translated.item_names {
        let [krate, .., impl_elem, method] = path.as_slice() else {
            continue;
        };
        let Some(method) = method["Ident"][0].as_str() else {
            continue;
        };
        let Some(trait_impl) = get(&translated.trait_impls, &impl_elem["Impl"]["Trait"]) else {
            continue;
        };
        if is_modelled(&translated.files, krate, trait_impl) {
            continue;
        }
        let Some(trait_decl) = get(&translated.trait_decls, &trait_impl.impl_trait["id"]) else {
            continue;
        };
        let trait_name = path_to_string(&trait_decl.item_meta.name);
        let Some(fields) = modelled.get(&trait_name) else {
            continue;
        };
        if key.get("Fun").is_none() || fields.contains(method) {
            continue;
        }
        let span = match get(&translated.fun_decls, &key["Fun"]) {
            Some(decl) => &decl.item_meta.span,
            None => &trait_impl.item_meta.span,
        };
        let path = path_to_string(path);
        found.push(match location(&translated.files, span) {
            Some(location) => format!("`{path}` ({location}) overrides `{trait_name}::{method}`"),
            None => format!("`{path}` overrides `{trait_name}::{method}`"),
        });
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const FILES: [&str; 2] = ["src/lib.rs", "/rustc/library/core/src/lib.rs"];

    const ITERATOR: [&str; 5] = ["core", "iter", "traits", "iterator", "Iterator"];

    /// An LLBC with one impl of `trait_path` per `(crate, file)` in `impls`,
    /// the file indexing [`FILES`], each naming `methods` as its own. Only the
    /// first method of the first impl is translated.
    fn llbc(trait_path: [&str; 5], impls: &[(&str, usize)], methods: &[&str]) -> String {
        let trait_name = trait_path.map(|ident| json!({"Ident": [ident, 0]}));
        let span = |file_id: usize, line: usize| json!({"Untagged": {"data": {"file_id": file_id, "beg": {"line": line, "col": 4}}}});
        let mut item_names = vec![];
        let mut fun_decls = vec![];
        let mut trait_impls = vec![];
        for (impl_id, (krate, file_id)) in impls.iter().enumerate() {
            trait_impls.push(json!({
                "item_meta": {"name": [], "span": span(*file_id, 7)},
                "impl_trait": {"id": 0},
            }));
            for method in methods {
                let name = json!([
                    {"Ident": [krate, 0]},
                    {"Impl": {"Trait": impl_id}},
                    {"Ident": [method, 0]},
                ]);
                let translated = impl_id == 0 && *method == methods[0];
                fun_decls.push(
                    translated
                        .then(|| json!({"item_meta": {"name": name, "span": span(*file_id, 9)}})),
                );
                item_names.push(json!({"key": {"Fun": fun_decls.len() - 1}, "value": name}));
            }
        }
        json!({"translated": {
            "files": FILES.map(|name| json!({"name": {"Local": name}})),
            "item_names": item_names,
            "fun_decls": fun_decls,
            "trait_decls": [{"item_meta": {"name": trait_name, "span": null}}],
            "trait_impls": trait_impls,
        }})
        .to_string()
    }

    #[test]
    fn models_parse() {
        assert!(modelled_methods()["core::iter::traits::iterator::Iterator"].contains("next"));
    }

    #[test]
    fn flags_overrides_of_left_out_methods_outside_the_sysroot() {
        let found = dropped_overrides(&llbc(
            ITERATOR,
            &[
                ("my_crate", 0),
                ("my_dependency", 0),
                ("alloc", 0),
                ("core", 1),
            ],
            &["fold", "next"],
        ))
        .unwrap();
        let fold = "overrides `core::iter::traits::iterator::Iterator::fold`";
        assert_eq!(
            found,
            [
                format!("`my_crate::{{impl}}::fold` (src/lib.rs:9) {fold}"),
                format!("`my_dependency::{{impl}}::fold` (src/lib.rs:7) {fold}"),
                format!("`alloc::{{impl}}::fold` (src/lib.rs:7) {fold}"),
            ]
        );
    }

    #[test]
    fn flags_double_ended_overrides_other_than_next_back() {
        let double_ended = [
            "core",
            "iter",
            "traits",
            "double_ended",
            "DoubleEndedIterator",
        ];
        let found = dropped_overrides(&llbc(
            double_ended,
            &[("my_dependency", 0)],
            &["rfold", "next_back"],
        ))
        .unwrap();
        assert_eq!(
            found,
            [
                "`my_dependency::{impl}::rfold` (src/lib.rs:9) overrides `core::iter::traits::double_ended::DoubleEndedIterator::rfold`"
            ]
        );
    }
}

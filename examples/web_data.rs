//! Writes what the HTML kit in `web/` is checked against and draws:
//! `web/gallery.json` ([`slopkit::element::gallery`]), `web/kinds.json` (each built-in
//! kind's JSON schema) and `web/icons.json` (the icon names [`slopkit::Icon::named`] takes).
//!
//!     cargo run --example web_data
use std::{fs, path::Path};

use slopkit::{Icon, element::{Widgets, gallery}};

fn main() {
    let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
    let write = |name: &str, value: serde_json::Value| {
        let text = serde_json::to_string_pretty(&value).expect("JSON") + "\n";
        fs::write(web.join(name), text).expect("write web data");
    };
    write("gallery.json", serde_json::to_value(gallery()).expect("an element is JSON"));
    write("kinds.json", serde_json::to_value(Widgets::builtin().schemas()).expect("schemas are JSON"));
    let names: Vec<String> = Icon::ALL.iter().map(|i| kebab(&format!("{i:?}"))).collect();
    write("icons.json", serde_json::to_value(names).expect("names are JSON"));
}

/// `FolderOpen` as `folder-open`.
fn kebab(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('-');
        }
        out.extend(c.to_lowercase());
    }
    out
}

use std::collections::{HashMap, HashSet};

use crate::doc::Doc;

pub fn load_links(docs: &mut HashMap<String, Doc>) {
    let mut edges = Vec::new();

    for (name, doc) in docs.iter() {
        for outlink_name in list_outlinks(name, doc.markdown.clone(), docs) {
            if docs.contains_key(&outlink_name) {
                edges.push((name.clone(), outlink_name));
            }
        }
    }

    for (from_doc, to_doc) in edges {
        if let Some(doc) = docs.get_mut(&from_doc) {
            doc.outlinks.push(to_doc.clone());
        }
        if let Some(other_doc) = docs.get_mut(&to_doc) {
            other_doc.inlinks.push(from_doc);
        }
    }

    let doc_keys: Vec<String> = docs.keys().map(|x| x.to_owned()).collect();
    for (name, doc) in docs.iter_mut() {
        let mut replacements = Vec::new();
        let mut slice_index = 0;
        while let Some(next) = &doc.markdown[slice_index..].find("[[") {
            slice_index += next + 2;
            let source_slice = &doc.markdown[slice_index..];
            let outlink_end = source_slice
                .find("|")
                .unwrap_or(999_999_999)
                .min(source_slice.find("]]").unwrap_or(999_999_999));
            if outlink_end == 999_999_999 {
                panic!("Invalid markdown in file {name}: unterminated wikilink: [[");
            }
            let outlink_name = &source_slice[0..outlink_end];
            if !doc_keys.contains(&outlink_name.to_owned()) {
                replacements.push(outlink_name.to_owned());
            }
        }
        for replacement in replacements {
            doc.markdown = doc
                .markdown
                .replace(
                    &format!("[[{replacement}]]"),
                    &format!("[[deadlink-{replacement}]]"),
                )
                .replace(
                    &format!("[[{replacement}|"),
                    &format!("[[deadlink-{replacement}|"),
                );
        }
    }
}

pub fn list_outlinks(
    name: &str,
    source: String,
    markdowns: &HashMap<String, Doc>,
) -> HashSet<String> {
    let mut outlinks = HashSet::new();
    let mut source_slice = &source[0..source.len()];

    while let Some(next) = source_slice.find("[[") {
        source_slice = &source_slice[next + 2..source_slice.len()];
        let outlink_end = source_slice
            .find("|")
            .unwrap_or(999_999_999)
            .min(source_slice.find("]]").unwrap_or(999_999_999));
        if outlink_end == 999_999_999 {
            panic!("Invalid markdown in file {name}: unterminated wikilink: [[");
        }
        let outlink_name = &source_slice[0..outlink_end];
        if !markdowns.contains_key(outlink_name) {
            continue;
        }
        outlinks.insert(outlink_name.to_owned());
    }

    outlinks
}

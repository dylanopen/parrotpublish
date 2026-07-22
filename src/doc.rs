use std::collections::HashMap;

use frontmatter_gen::Value;

#[derive(PartialEq)]
pub struct Doc {
    pub markdown: String,
    pub properties: HashMap<String, Value>,
    pub inlinks: Vec<String>,
    pub outlinks: Vec<String>,
}

impl Doc {
    pub fn new(markdown: String, properties: HashMap<String, Value>) -> Doc {
        Doc {
            markdown,
            properties,
            inlinks: Vec::new(),
            outlinks: Vec::new(),
        }
    }

    pub fn insert_properties(&mut self) {
        self.properties.insert(
            "outlinks".to_owned(),
            Value::String(self.outlinks.join("\n")),
        );
        self.properties
            .insert("inlinks".to_owned(), Value::String(self.inlinks.join("\n")));
    }
}

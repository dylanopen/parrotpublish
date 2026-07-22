use std::collections::HashMap;

use frontmatter_gen::Value;

pub fn parse(markdown: &str) -> (HashMap<String, Value>, &str) {
    let Ok((frontmatter, markdown)) = frontmatter_gen::extract(markdown) else {
        return (HashMap::new(), markdown);
    };
    (frontmatter.0, markdown)
}

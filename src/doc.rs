#[derive(Eq, PartialEq)]
pub struct Doc {
    pub markdown: String,
    pub inlinks: Vec<String>,
    pub outlinks: Vec<String>,
}


impl Doc {
    pub fn new(markdown: String) -> Doc  {
        Doc {
            markdown,
            inlinks: Vec::new(),
            outlinks: Vec::new(),
        }
    }

}

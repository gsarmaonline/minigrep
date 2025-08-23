pub struct Searcher {
    content: String,
}

impl Searcher {
    pub fn new(content: String) -> Searcher {
        Searcher { content: content }
    }
    pub fn find(&self, query: String) -> String {
        return String::new();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "Duct";
        let content = "ts";

        let searcher: Searcher = Searcher::new(String::from("some content"));

        assert_eq!(
            String::from("some string"),
            searcher.find(String::from(query))
        );
    }
}

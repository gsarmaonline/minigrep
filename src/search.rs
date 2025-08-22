pub fn search(query: &str, content: &str) -> Vec<&str> {
    return "";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "Duct";
        let content = "ts";

        assert_eq!(vec!["some string"], search(query, content));
    }
}

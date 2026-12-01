use yew::Classes;

/// Merges a slice of class strings into a clean `yew::Classes`,
/// ignoring empty or whitespace-only entries.
pub fn cn(inputs: &[&str]) -> Classes {
    let mut classes = Classes::new();
    for input in inputs {
        for token in input.split_whitespace() {
            if !token.is_empty() {
                classes.push(token.to_owned());
            }
        }
    }
    classes
}

/// Conditional class helper paired with `cn`.
pub fn cn_if(condition: bool, class_name: &str) -> &str {
    if condition { class_name } else { "" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_and_trims_classes() {
        let result = cn(&[
            "px-4 py-2",
            "",
            "  bg-emerald-500  ",
            cn_if(false, "hidden"),
        ]);
        let rendered = result.to_string();
        assert!(rendered.contains("px-4"));
        assert!(rendered.contains("py-2"));
        assert!(rendered.contains("bg-emerald-500"));
        assert!(!rendered.contains("hidden"));
    }
}

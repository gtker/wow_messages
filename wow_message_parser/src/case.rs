//! Case conversion that splits words in the same way as the `heck` crate.

pub(crate) trait Case {
    fn to_snake_case(&self) -> String;
    fn to_shouty_snake_case(&self) -> String;
    fn to_pascal_case(&self) -> String;
    fn to_title_case(&self) -> String;
}

impl Case for str {
    fn to_snake_case(&self) -> String {
        words(self)
            .iter()
            .map(|w| w.to_lowercase())
            .collect::<Vec<_>>()
            .join("_")
    }

    fn to_shouty_snake_case(&self) -> String {
        words(self)
            .iter()
            .map(|w| w.to_uppercase())
            .collect::<Vec<_>>()
            .join("_")
    }

    fn to_pascal_case(&self) -> String {
        words(self).iter().map(|w| capitalize(w)).collect()
    }

    fn to_title_case(&self) -> String {
        words(self)
            .iter()
            .map(|w| capitalize(w))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(c) => c
            .to_uppercase()
            .chain(chars.flat_map(|c| c.to_lowercase()))
            .collect(),
        None => String::new(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Boundary,
    Lowercase,
    Uppercase,
}

fn words(s: &str) -> Vec<&str> {
    let mut out = Vec::new();

    for word in s.split(|c: char| !c.is_alphanumeric()) {
        let mut chars = word.char_indices().peekable();
        let mut init = 0;
        let mut mode = Mode::Boundary;

        while let Some((i, c)) = chars.next() {
            let Some(&(next_i, next)) = chars.peek() else {
                out.push(&word[init..]);
                break;
            };

            let next_mode = if c.is_lowercase() {
                Mode::Lowercase
            } else if c.is_uppercase() {
                Mode::Uppercase
            } else {
                mode
            };

            if next_mode == Mode::Lowercase && next.is_uppercase() {
                out.push(&word[init..next_i]);
                init = next_i;
                mode = Mode::Boundary;
            } else if mode == Mode::Uppercase && c.is_uppercase() && next.is_lowercase() {
                out.push(&word[init..i]);
                init = i;
                mode = Mode::Boundary;
            } else {
                mode = next_mode;
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::Case;

    #[test]
    fn conversions() {
        assert_eq!("CamelCase".to_snake_case(), "camel_case");
        assert_eq!(
            "MixedUP CamelCase, with some Spaces".to_snake_case(),
            "mixed_up_camel_case_with_some_spaces"
        );
        assert_eq!(
            "this-contains_ ALLKinds OfWord_Boundaries".to_snake_case(),
            "this_contains_all_kinds_of_word_boundaries"
        );
        assert_eq!("SMSG_AUTH_RESPONSE".to_pascal_case(), "SmsgAuthResponse");
        assert_eq!("u8Array".to_shouty_snake_case(), "U8_ARRAY");
        assert_eq!("some_title".to_title_case(), "Some Title");
    }
}

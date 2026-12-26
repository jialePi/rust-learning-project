use rust_learning_project::{TerminalText, fundamentals::first_word};

fn lengths(text: &str) -> (usize, usize) {
    (text.len(), text.chars().count())
}

fn append_rust(text: &mut String) {
    text.push_str(" Rust");
}

fn main() -> Result<(), String> {
    let args = rust_learning_project::cli_args()?;
    rust_learning_project::write_example(|out| {
        let mut message = if args.is_empty() {
            let name = String::from("Hello");
            let (len, _) = lengths(&name);
            writeln!(out, "'{name}' length = {len}")?;
            String::from("Learning")
        } else {
            let text = args.join(" ");
            let (bytes, scalars) = lengths(&text);
            writeln!(
                out,
                "'{}' UTF-8 bytes = {bytes}, Unicode scalar values = {scalars}",
                TerminalText(&text)
            )?;
            text
        };

        append_rust(&mut message);
        writeln!(out, "message = {}", TerminalText(&message))?;

        let word = first_word(&message);
        writeln!(out, "first word = {}", TerminalText(word))?;

        let moved = message;
        writeln!(out, "ownership moved to 'moved': {}", TerminalText(&moved))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_and_unicode_scalar_counts_differ() {
        assert_eq!(lengths(""), (0, 0));
        assert_eq!(lengths("Hello"), (5, 5));
        assert_eq!(lengths("学习"), (6, 2));
        assert_eq!(lengths("🚀"), (4, 1));
        assert_eq!(lengths("e\u{301}"), (3, 2));
    }

    #[test]
    fn the_slice_borrows_the_prefix_up_to_the_first_ascii_space() {
        for prefix in ["", "学习", "🚀", "a\tb", "a\u{3000}b"] {
            let mut text = String::from(prefix);
            append_rust(&mut text);
            let word = first_word(&text);
            assert_eq!(word, prefix);
            assert_eq!(word.as_ptr(), text.as_ptr());
            assert_eq!(text, format!("{prefix} Rust"));
        }
    }
}

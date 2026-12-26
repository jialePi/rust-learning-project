use rust_learning_project::{cli_args, intermediate::word_frequency};
use std::collections::{BTreeMap, HashMap};

fn count_exact(text: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    counts
}

fn word_report(args: &[String]) -> String {
    let text = if args.is_empty() {
        String::from("rust makes systems programming safer and rust makes learning fun")
    } else {
        args.join(" ")
    };

    // Both counters use HashMap. Order their keys only for this comparison.
    let exact: BTreeMap<_, _> = count_exact(&text).into_iter().collect();
    let lowercase: BTreeMap<_, _> = word_frequency(&text).into_iter().collect();
    format!("exact = {exact:?}\nlowercase = {lowercase:?}")
}

fn main() -> Result<(), String> {
    let args = cli_args()?;
    let numbers = [1, 2, 3, 4, 5, 6];
    let squared_even: Vec<i32> = numbers
        .iter()
        .filter(|number| *number % 2 == 0)
        .map(|number| number * number)
        .collect();

    rust_learning_project::write_example(|out| {
        writeln!(out, "squared_even = {squared_even:?}")?;
        writeln!(out, "{}", word_report(&args))
    })
}

#[cfg(test)]
mod tests {
    use super::word_report;

    #[test]
    fn separate_arguments_and_a_quoted_phrase_give_the_same_comparison() {
        let report = word_report(&["Rust".into(), "rust".into()]);
        assert_eq!(report, word_report(&["Rust rust".into()]));
        assert_eq!(
            report,
            "exact = {\"Rust\": 1, \"rust\": 1}\nlowercase = {\"rust\": 2}"
        );
    }

    #[test]
    fn split_on_unicode_whitespace_and_preserve_punctuation() {
        let report = word_report(&["学习\u{3000}学习\tRust!\nRUST".into()]);
        assert_eq!(
            report,
            "exact = {\"RUST\": 1, \"Rust!\": 1, \"学习\": 2}\nlowercase = {\"rust\": 1, \"rust!\": 1, \"学习\": 2}"
        );
    }

    #[test]
    fn only_an_absent_input_uses_the_sample_sentence() {
        let sample = word_report(&[]);
        assert!(sample.contains("\"makes\": 2"));
        assert!(sample.contains("\"rust\": 2"));
        assert_eq!(word_report(&["".into()]), "exact = {}\nlowercase = {}");
    }
}

use std::collections::HashMap;

pub fn parse_number(input: &str) -> Result<i32, String> {
    input
        .trim()
        .parse::<i32>()
        .map_err(|error| format!("无法解析 '{input}': {error}"))
}

pub fn half_of_even(input: &str) -> Result<i32, String> {
    let number = parse_number(input)?;
    if number % 2 == 0 {
        Ok(number / 2)
    } else {
        Err(format!("{number} 不是偶数"))
    }
}

pub fn word_frequency(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }

    counts
}

/// Borrow the first maximum. Return None for an empty slice or an undefined
/// comparison, including a single NaN compared with itself.
pub fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut largest = items.first()?;
    for item in items {
        if item.partial_cmp(largest)?.is_gt() {
            largest = item;
        }
    }

    Some(largest)
}

pub fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

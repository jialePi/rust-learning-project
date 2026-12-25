use std::collections::HashMap;

fn even_squares(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .filter(|value| **value % 2 == 0)
        .map(|value| value * value)
        .collect()
}

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }

    counts
}

#[cfg(not(test))]
fn main() {
    println!("{:?}", even_squares(&[1, 2, 3, 4, 5, 6]));
    println!("{:?}", count_words("rust rust ownership borrow"));
}

#[cfg(test)]
mod checks;

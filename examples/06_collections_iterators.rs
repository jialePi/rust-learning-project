use std::collections::HashMap;

fn word_frequency(text: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    counts
}

fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];
    let squared_even: Vec<i32> = numbers
        .iter()
        .filter(|number| *number % 2 == 0)
        .map(|number| number * number)
        .collect();

    println!("squared_even = {:?}", squared_even);

    let counts = word_frequency("rust makes systems programming safer and rust makes learning fun");
    println!("word_frequency = {:?}", counts);
}

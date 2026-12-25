use std::collections::HashMap;

fn even_squares(values: &[i32]) -> Vec<i32> {
    todo!("筛选偶数并平方")
}

fn count_words(text: &str) -> HashMap<String, usize> {
    todo!("统计单词频率")
}

#[cfg(not(test))]
fn main() {
    println!("{:?}", even_squares(&[1, 2, 3, 4, 5, 6]));
    println!("{:?}", count_words("rust rust ownership borrow"));
}

#[cfg(test)]
mod checks;

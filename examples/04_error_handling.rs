fn parse_number(input: &str) -> Result<i32, String> {
    input
        .trim()
        .parse::<i32>()
        .map_err(|error| format!("无法解析 '{input}': {error}"))
}

fn half_of_even(input: &str) -> Result<i32, String> {
    let number = parse_number(input)?;
    if number % 2 == 0 {
        Ok(number / 2)
    } else {
        Err(format!("{number} 不是偶数"))
    }
}

fn main() {
    for sample in ["18", "7", "abc"] {
        match half_of_even(sample) {
            Ok(value) => println!("{sample} -> {value}"),
            Err(error) => println!("error: {error}"),
        }
    }
}

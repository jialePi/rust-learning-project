fn parse_and_half_even(input: &str) -> Result<i32, String> {
    let value = input
        .trim()
        .parse::<i32>()
        .map_err(|error| format!("parse error: {error}"))?;

    if value % 2 == 0 {
        Ok(value / 2)
    } else {
        Err(format!("{value} is not even"))
    }
}

#[cfg(not(test))]
fn main() {
    for sample in ["20", "9", "abc"] {
        println!("{:?}", parse_and_half_even(sample));
    }
}

#[cfg(test)]
mod checks;

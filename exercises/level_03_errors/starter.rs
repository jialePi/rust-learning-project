fn parse_and_half_even(input: &str) -> Result<i32, String> {
    todo!("解析字符串并返回偶数的一半")
}

#[cfg(not(test))]
fn main() {
    for sample in ["20", "9", "abc"] {
        println!("{:?}", parse_and_half_even(sample));
    }
}

#[cfg(test)]
mod checks;

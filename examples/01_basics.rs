use rust_learning_project::fundamentals::{add, describe_score};

fn example_counter(args: &[String]) -> Result<u32, &'static str> {
    let end = match args {
        [] => 5,
        [value] => value
            .parse::<u32>()
            .map_err(|_| "Choose an integer from 0 to 92681 · 请输入 0 到 92681 之间的整数")?,
        _ => return Err("Use one endpoint · 示例 cargo run --example 01_basics -- 10"),
    };

    let mut counter = 0_u32;
    for number in 1..=end {
        // Stop on the first overflow in both debug and release builds.
        counter = counter.checked_add(number).ok_or(
            "Sum exceeds u32. Try 92681 or less · 求和超出 u32 范围，请试试 92681 或更小的数",
        )?;
    }
    Ok(counter)
}

fn main() -> Result<(), String> {
    let name = "Rust";
    let counter = example_counter(&rust_learning_project::cli_args()?)?;
    let tuple = ("language", 2015);
    let numbers = [1, 2, 3, 4];

    rust_learning_project::write_example(|out| {
        writeln!(out, "Hello, {name}!")?;
        writeln!(out, "1 + 2 = {}", add(1, 2))?;
        writeln!(out, "counter = {counter}")?;
        writeln!(out, "tuple = ({}, {})", tuple.0, tuple.1)?;
        writeln!(out, "array sum seed = {}", numbers.iter().sum::<i32>())?;
        writeln!(out, "score result = {}", describe_score(88))
    })
}

#[cfg(test)]
mod tests {
    use super::example_counter;

    #[test]
    fn optional_endpoint_includes_the_last_value() {
        assert_eq!(example_counter(&[]), Ok(15));
        assert_eq!(example_counter(&["0".into()]), Ok(0));
        assert_eq!(example_counter(&["10".into()]), Ok(55));
        assert_eq!(example_counter(&["100".into()]), Ok(5050));
    }

    #[test]
    fn invalid_or_overflowing_ranges_do_not_print_a_wrong_total() {
        assert_eq!(example_counter(&["92681".into()]), Ok(4_294_930_221));
        for raw in ["", "-1", "abc", "92682", "4294967295", "4294967296"] {
            assert!(example_counter(&[raw.into()]).is_err(), "{raw}");
        }
        assert!(example_counter(&["2".into(), "3".into()]).is_err());
    }
}

use super::*;

#[test]
fn trim_and_halve_even_numbers() {
    for (input, half) in [("20", 10), ("  -8\n", -4), ("0", 0)] {
        assert_eq!(parse_and_half_even(input), Ok(half), "{input:?}");
    }
}

#[test]
fn reject_odd_invalid_and_out_of_range_values() {
    for input in ["9", "-5", "abc", "  ", "2147483648"] {
        assert!(parse_and_half_even(input).is_err(), "{input:?}");
    }
}

use super::*;

#[test]
fn even_squares_preserve_order_and_repeats() {
    assert_eq!(even_squares(&[-4, 1, 0, 2, 2]), [16, 0, 4, 4]);
    assert!(even_squares(&[]).is_empty());
    assert!(even_squares(&[1, -3]).is_empty());
}

#[test]
fn split_on_whitespace_and_keep_case() {
    let counts = count_words("Rust\trust\n rust 学习 学习");
    assert_eq!(counts.len(), 3);
    assert_eq!(counts.get("Rust"), Some(&1));
    assert_eq!(counts.get("rust"), Some(&2));
    assert_eq!(counts.get("学习"), Some(&2));
    assert!(count_words("   ").is_empty());
}

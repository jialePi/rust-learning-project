use super::*;

#[test]
fn length_is_the_number_of_utf8_bytes() {
    assert_eq!(length_of(""), 0);
    assert_eq!(length_of("hello"), 5);
    assert_eq!(length_of("学习"), 6);
}

#[test]
fn append_uses_the_borrowed_string() {
    let mut message = String::from("hello");
    append_world(&mut message);
    assert_eq!(message, "hello world");
}

#[test]
fn first_word_is_a_slice_up_to_the_first_space() {
    let input = String::from("你好 Rust");
    let word = first_word(&input);
    assert_eq!(word, "你好");
    assert_eq!(word.as_ptr(), input.as_ptr(), "return a slice of the input");
    assert_eq!(first_word("hello"), "hello");
    assert_eq!(first_word(" leading"), "");
    assert_eq!(first_word(""), "");
}

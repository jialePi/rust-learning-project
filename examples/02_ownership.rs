fn calculate_length(text: &str) -> usize {
    text.len()
}

fn append_rust(text: &mut String) {
    text.push_str(" Rust");
}

fn first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(index) => &text[..index],
        None => text,
    }
}

fn main() {
    let name = String::from("Hello");
    let len = calculate_length(&name);
    println!("'{name}' length = {len}");

    let mut message = String::from("Learning");
    append_rust(&mut message);
    println!("message = {message}");

    let word = first_word(&message);
    println!("first word = {word}");

    let moved = message;
    println!("ownership moved to 'moved': {moved}");
}

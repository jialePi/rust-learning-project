fn length_of(text: &str) -> usize {
    text.len()
}

fn append_world(text: &mut String) {
    text.push_str(" world");
}

fn first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(index) => &text[..index],
        None => text,
    }
}

#[cfg(not(test))]
fn main() {
    let mut message = String::from("hello");
    append_world(&mut message);
    println!("len = {}", length_of(&message));
    println!("first = {}", first_word(&message));
}

#[cfg(test)]
mod checks;

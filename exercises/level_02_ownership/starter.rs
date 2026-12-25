fn length_of(text: &str) -> usize {
    todo!("返回长度")
}

fn append_world(text: &mut String) {
    todo!("追加 world")
}

fn first_word(text: &str) -> &str {
    todo!("返回第一个单词")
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

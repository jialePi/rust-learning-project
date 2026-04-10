pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn describe_score(score: i32) -> &'static str {
    if score >= 90 {
        "excellent"
    } else if score >= 60 {
        "pass"
    } else {
        "fail"
    }
}

pub fn first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(index) => &text[..index],
        None => text,
    }
}

pub fn factorial(n: u32) -> u32 {
    (1..=n).product::<u32>().max(1)
}

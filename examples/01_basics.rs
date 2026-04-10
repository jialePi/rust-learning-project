fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn describe_score(score: i32) -> &'static str {
    if score >= 90 {
        "excellent"
    } else if score >= 60 {
        "pass"
    } else {
        "fail"
    }
}

fn main() {
    let name = "Rust";
    let mut counter = 0;

    for number in 1..=5 {
        counter += number;
    }

    let tuple = ("language", 2015);
    let numbers = [1, 2, 3, 4];

    println!("Hello, {name}!");
    println!("1 + 2 = {}", add(1, 2));
    println!("counter = {counter}");
    println!("tuple = ({}, {})", tuple.0, tuple.1);
    println!("array sum seed = {}", numbers.iter().sum::<i32>());
    println!("score result = {}", describe_score(88));
}

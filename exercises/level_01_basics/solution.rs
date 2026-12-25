fn sum_to(n: u32) -> u32 {
    (1..=n).sum()
}

fn grade(score: u32) -> &'static str {
    if score >= 90 {
        "A"
    } else if score >= 75 {
        "B"
    } else {
        "C"
    }
}

#[cfg(not(test))]
fn main() {
    println!("sum_to(10) = {}", sum_to(10));
    println!("grade(95) = {}", grade(95));
}

#[cfg(test)]
mod checks;

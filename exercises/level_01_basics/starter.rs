fn sum_to(n: u32) -> u32 {
    todo!("实现 1..=n 的求和")
}

fn grade(score: u32) -> &'static str {
    todo!("返回 A / B / C")
}

#[cfg(not(test))]
fn main() {
    println!("sum_to(10) = {}", sum_to(10));
    println!("grade(95) = {}", grade(95));
}

#[cfg(test)]
mod checks;

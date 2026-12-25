use rust_learning_project::intermediate::largest;
use std::fmt::Display;

trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    title: String,
    author: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}

fn notify<T: Summary + Display>(item: &T) {
    println!("summary = {}", item.summarize());
    println!("display = {item}");
}

impl Display for Article {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.title, self.author)
    }
}

fn main() {
    let numbers = vec![3, 8, 2, 13, 5];
    println!("largest number = {:?}", largest(&numbers));
    println!("empty slice = {:?}", largest::<i32>(&[]));
    println!("with NaN = {:?}", largest(&[1.0, f64::NAN]));

    let article = Article {
        title: String::from("Rust Learning"),
        author: String::from("Codex"),
    };

    notify(&article);
}

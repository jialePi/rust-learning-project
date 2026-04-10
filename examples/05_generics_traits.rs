use std::fmt::Display;

fn largest<T: PartialOrd>(items: &[T]) -> &T {
    let mut largest = &items[0];

    for item in items {
        if item > largest {
            largest = item;
        }
    }

    largest
}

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
    println!("largest number = {}", largest(&numbers));

    let article = Article {
        title: String::from("Rust Learning"),
        author: String::from("Codex"),
    };

    notify(&article);
}

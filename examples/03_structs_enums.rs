#[derive(Debug)]
struct User {
    username: String,
    active: bool,
    sign_in_count: u64,
}

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

fn handle_message(message: Message) {
    match message {
        Message::Quit => println!("received quit"),
        Message::Move { x, y } => println!("move to ({x}, {y})"),
        Message::Write(text) => println!("text message: {text}"),
    }
}

fn main() {
    let user = User {
        username: String::from("pokel"),
        active: true,
        sign_in_count: 3,
    };

    println!("user = {:?}", user);
    println!(
        "username = {}, active = {}, sign_ins = {}",
        user.username, user.active, user.sign_in_count
    );

    handle_message(Message::Move { x: 8, y: 13 });
    handle_message(Message::Write(String::from("Rust enum is powerful")));
    handle_message(Message::Quit);
}

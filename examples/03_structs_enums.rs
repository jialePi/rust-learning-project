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

fn handle_message(message: Message) -> String {
    match message {
        Message::Quit => String::from("received quit"),
        Message::Move { x, y } => format!("move to ({x}, {y})"),
        Message::Write(text) => format!("text message: {text}"),
    }
}

fn main() -> Result<(), String> {
    let user = User {
        username: String::from("pokel"),
        active: true,
        sign_in_count: 3,
    };

    let messages = [
        Message::Move { x: 8, y: 13 },
        Message::Write(String::from("Rust enum is powerful")),
        Message::Quit,
    ];
    rust_learning_project::write_example(|out| {
        writeln!(out, "user = {:?}", user)?;
        writeln!(
            out,
            "username = {}, active = {}, sign_ins = {}",
            user.username, user.active, user.sign_in_count
        )?;
        for message in messages {
            writeln!(out, "{}", handle_message(message))?;
        }
        Ok(())
    })
}

use crossterm::{style::Stylize, terminal::size};

pub fn badge(x: &str) -> String {
    let short: String = x.chars().take(7).collect();
    format!("{short:^7}")
}

pub fn ok(message: &str) {
    info(message, "ok");
}

pub fn info(message: &str, x: &str) {
    let width = size().expect("failed to get window size").0 as usize;
    let label = badge(x);
    let padding = width
        .saturating_sub(message.chars().count())
        .saturating_sub(8)
        .saturating_sub(6);
    println!(
        "{} {}{}{}{}{}",
        "*".green().bold(),
        message.white(),
        " ".repeat(padding),
        "[ ".cyan().bold(),
        label.green().bold(),
        " ]".cyan().bold()
    );
}
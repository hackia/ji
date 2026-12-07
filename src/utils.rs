use crossterm::{style::Stylize, terminal::size};

pub fn badge(x: &str) -> String {
    let short: String = x.chars().take(7).collect();
    format!("{short:^7}")
}

pub fn ok(message: &str) {
    info(message, "ok");
}

pub fn justified(text: &str) {
    let width = size()
        .map(|(w, _)| w as usize)
        .unwrap_or(80)
        .clamp(40, 100);
    let mut settings = justify::Settings::default();
    settings.width = width.saturating_sub(4);
    let text = justify::justify(text, &settings);
    for line in text.lines() {
        if !line.is_empty() {
            println!("  {line}");
        }
    }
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
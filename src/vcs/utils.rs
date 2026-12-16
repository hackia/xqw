use crossterm::{style::Stylize, terminal::size};
pub fn badge(x: &str) -> String {
    let short: String = x.chars().take(8).collect();
    format!("{short:^8}")
}

/// Returns a formatted badge for the given string.
///
/// # Arguments
///
/// * `x` - The string to format as a badge.
///
/// # Example
///
/// ```no_run
/// use crate::vcs::utils::badge;
///
/// let b = badge("123456789");
/// println!("{}", b);
/// ```
/// Prints an "ok" message with a formatted badge.
///
/// # Arguments
///
/// * `message` - The message to display.
/// # Example
///
/// ```no_run
/// use crate::vcs::utils::ok;
///
/// ok("Operation successful");
/// ```
pub fn ok(message: &str) {
    info(message, "ok");
}

/// Prints the given text justified to the terminal width.
///
/// # Arguments
///
/// * `text` - The text to justify.
///
/// # Example
///
/// ```no_run
/// use crate::vcs::utils::justified;
///
/// justified("This is a justified text example.");
/// ```
pub fn justified(text: &str) {
    let width = size().map(|(w, _)| w as usize).unwrap_or(80).clamp(40, 100);
    let mut settings = justify::Settings::default();
    settings.width = width.saturating_sub(4);
    let text = justify::justify(text, &settings);
    for line in text.lines() {
        if !line.is_empty() {
            println!("  {line}");
        }
    }
}
/// Prints an informational message with a formatted badge.
///
/// # Arguments
///
/// * `message` - The message to display.
/// * `x` - The string to format as a badge.
///
/// # Example
///
/// ```no_run
/// use crate::vcs::utils::info;
///
/// info("Operation in progress", "info");
/// ```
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

use ratatui::style::Color;

pub const COLOR_BG: Color      = Color::Rgb(9,   9,   11);
pub const COLOR_SURFACE: Color = Color::Rgb(24,  24,  27);
pub const COLOR_BORDER: Color  = Color::Rgb(63,  63,  70);
pub const COLOR_TEXT: Color    = Color::Rgb(244, 244, 245);
pub const COLOR_MUTED: Color   = Color::Rgb(113, 113, 122);
pub const COLOR_ACCENT: Color  = Color::Rgb(59,  130, 246);
pub const COLOR_WARNING: Color = Color::Rgb(234, 179, 8);
pub const COLOR_DANGER: Color  = Color::Rgb(239, 68,  68);
pub const COLOR_SUCCESS: Color = Color::Rgb(34,  197, 94);

pub const HISTORY_SIZE: usize = 60;
pub const MAX_PROCESSES: usize = 100;

pub fn usage_color(percent: f32) -> Color {
    match percent as u32 {
        0..=60 => COLOR_SUCCESS,
        61..=85 => COLOR_WARNING,
        _ => COLOR_DANGER,
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit_idx = 0;

    while value >= 1024.0 && unit_idx < UNITS.len() - 1 {
        value /= 1024.0;
        unit_idx += 1;
    }

    if unit_idx == 0 {
        format!("{} B", bytes)
    } else {
        format!("{:.1} {}", value, UNITS[unit_idx])
    }
}

pub fn format_percent(value: f32) -> String {
    format!("{:5.1}%", value)
}

use ratatui::style::Color;

pub const COLOR_BG: Color = Color::Rgb(9, 9, 11);
pub const COLOR_SURFACE: Color = Color::Rgb(24, 24, 27);
pub const COLOR_BORDER: Color = Color::Rgb(63, 63, 70);
pub const COLOR_TEXT: Color = Color::Rgb(244, 244, 245);
pub const COLOR_MUTED: Color = Color::Rgb(113, 113, 122);
pub const COLOR_ACCENT: Color = Color::Rgb(59, 130, 246);
pub const COLOR_WARNING: Color = Color::Rgb(234, 179, 8);
pub const COLOR_DANGER: Color = Color::Rgb(239, 68, 68);
pub const COLOR_SUCCESS: Color = Color::Rgb(34, 197, 94);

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_below_a_kilobyte_stay_in_plain_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(999), "999 B");
        assert_eq!(format_bytes(1023), "1023 B");
    }

    #[test]
    fn bytes_step_up_at_1024_not_1000() {
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MB");
        assert_eq!(format_bytes(1024 * 1024 * 1024), "1.0 GB");
    }

    #[test]
    fn byte_units_stop_at_terabytes_instead_of_running_off_the_table() {
        let two_pb = 2 * 1024_u64.pow(5);
        assert_eq!(format_bytes(two_pb), "2048.0 TB");
    }

    #[test]
    fn percentages_are_padded_to_a_fixed_width_so_columns_line_up() {
        assert_eq!(format_percent(0.0), "  0.0%");
        assert_eq!(format_percent(7.25), "  7.2%");
        assert_eq!(format_percent(100.0), "100.0%");
        assert_eq!(format_percent(0.0).len(), format_percent(100.0).len());
    }

    #[test]
    fn usage_colour_thresholds_are_green_amber_red() {
        assert_eq!(usage_color(0.0), COLOR_SUCCESS);
        assert_eq!(usage_color(60.0), COLOR_SUCCESS);
        assert_eq!(usage_color(61.0), COLOR_WARNING);
        assert_eq!(usage_color(85.0), COLOR_WARNING);
        assert_eq!(usage_color(86.0), COLOR_DANGER);
        assert_eq!(usage_color(100.0), COLOR_DANGER);
    }
}

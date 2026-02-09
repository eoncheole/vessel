use vessel::config::Config;
use vessel::config::theme::ThemeColor;
use ratatui::style::Color;

// === Config defaults ===

#[test]
fn test_config_default_show_hidden_false() {
    let config = Config::default();
    assert!(!config.general.show_hidden);
}

#[test]
fn test_config_default_show_preview_true() {
    let config = Config::default();
    assert!(config.general.preview_enabled);
}

#[test]
fn test_config_default_panel_ratio() {
    let config = Config::default();
    assert!((config.panel_ratio - 0.5).abs() < f32::EPSILON);
}

#[test]
fn test_config_default_sort() {
    let config = Config::default();
    assert_eq!(config.general.default_sort, "name");
}

#[test]
fn test_config_path_contains_vessel() {
    let path = Config::global_config_path();
    assert!(path.to_string_lossy().contains("vessel"));
    assert!(path.to_string_lossy().contains("config.toml"));
}

#[test]
fn test_config_load_missing_file_returns_defaults() {
    // Config::load falls back to defaults when no config file exists
    // This should not error on a clean system
    let result = Config::load();
    assert!(result.is_ok());
}

// === ThemeColor conversion ===

#[test]
fn test_theme_color_hex_black() {
    let color = ThemeColor::Hex("#000000".to_string());
    assert_eq!(color.to_color(), Color::Rgb(0, 0, 0));
}

#[test]
fn test_theme_color_hex_red() {
    let color = ThemeColor::Hex("#ff0000".to_string());
    assert_eq!(color.to_color(), Color::Rgb(255, 0, 0));
}

#[test]
fn test_theme_color_hex_green() {
    let color = ThemeColor::Hex("#00ff00".to_string());
    assert_eq!(color.to_color(), Color::Rgb(0, 255, 0));
}

#[test]
fn test_theme_color_hex_yellow() {
    let color = ThemeColor::Hex("#ffff00".to_string());
    assert_eq!(color.to_color(), Color::Rgb(255, 255, 0));
}

#[test]
fn test_theme_color_hex_blue() {
    let color = ThemeColor::Hex("#0000ff".to_string());
    assert_eq!(color.to_color(), Color::Rgb(0, 0, 255));
}

#[test]
fn test_theme_color_hex_magenta() {
    let color = ThemeColor::Hex("#ff00ff".to_string());
    assert_eq!(color.to_color(), Color::Rgb(255, 0, 255));
}

#[test]
fn test_theme_color_hex_cyan() {
    let color = ThemeColor::Hex("#00ffff".to_string());
    assert_eq!(color.to_color(), Color::Rgb(0, 255, 255));
}

#[test]
fn test_theme_color_hex_white() {
    let color = ThemeColor::Hex("#ffffff".to_string());
    assert_eq!(color.to_color(), Color::Rgb(255, 255, 255));
}

#[test]
fn test_theme_color_hex_invalid_falls_back_to_reset() {
    let color = ThemeColor::Hex("nonexistent".to_string());
    assert_eq!(color.to_color(), Color::Reset);
}

#[test]
fn test_theme_color_rgb() {
    let color = ThemeColor::Rgb {
        r: 255,
        g: 128,
        b: 0,
    };
    assert_eq!(color.to_color(), Color::Rgb(255, 128, 0));
}

#[test]
fn test_theme_color_rgb_black() {
    let color = ThemeColor::Rgb { r: 0, g: 0, b: 0 };
    assert_eq!(color.to_color(), Color::Rgb(0, 0, 0));
}

#[test]
fn test_theme_color_rgb_white() {
    let color = ThemeColor::Rgb {
        r: 255,
        g: 255,
        b: 255,
    };
    assert_eq!(color.to_color(), Color::Rgb(255, 255, 255));
}

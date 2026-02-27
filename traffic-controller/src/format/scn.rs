//! Форматы данных для дорожных контроллеров
//!
//! Содержит специфические для предметной области форматы,
//! такие как SCN, STCIP и другие.

use traffic_utils::converters::to_ascii_delimited;

/// Преобразует строку в SCN-формат для дорожных контроллеров
/// 
/// SCN-формат используется в различных протоколах для представления
/// строковых значений в виде ASCII-кодов с префиксом.
/// 
/// # Формат
/// `.1.{длина}.{ascii_коды_через_точку}`
/// 
/// # Аргументы
/// * `s` - входная строка (пробелы в начале и конце будут обрезаны)
/// 
/// # Пример
/// ```
/// use traffic_controller::format::scn::to_scn_format;
/// 
/// let result = to_scn_format("CO4554");
/// assert_eq!(result, ".1.6.67.79.52.53.53.52");
/// 
/// let result = to_scn_format("  ABC  ");
/// assert_eq!(result, ".1.3.65.66.67");
/// ```
pub fn to_scn_format(s: &str) -> String {
    let trimmed = s.trim();
    let len = trimmed.len();
    let codes_str = to_ascii_delimited(trimmed, ".");
    format!(".1.{}.{}", len, codes_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_scn_format_normal_string() {
        assert_eq!(
            to_scn_format("CO4554"),
            ".1.6.67.79.52.53.53.52"
        );
    }

    #[test]
    fn test_to_scn_format_short_string() {
        assert_eq!(
            to_scn_format("ABC"),
            ".1.3.65.66.67"
        );
    }

    #[test]
    fn test_to_scn_format_with_spaces() {
        assert_eq!(
            to_scn_format("  TEST  "),
            ".1.4.84.69.83.84"
        );
    }

    #[test]
    fn test_to_scn_format_empty_string() {
        assert_eq!(
            to_scn_format(""),
            ".1.0."
        );
    }

    #[test]
    fn test_to_scn_format_spaces_only() {
        assert_eq!(
            to_scn_format("   "),
            ".1.0."
        );
    }

    #[test]
    fn test_to_scn_format_special_chars() {
        assert_eq!(
            to_scn_format("A!B@C"),
            ".1.5.65.33.66.64.67"
        );
    }

    #[test]
    fn test_to_scn_format_russian() {
        // Русские буквы в ASCII не входят, будут как байты в UTF-8
        let result = to_scn_format("Тест");
        // Каждый русский символ в UTF-8 занимает 2 байта
        assert!(result.starts_with(".1.8.")); // длина 8 байт
    }
}
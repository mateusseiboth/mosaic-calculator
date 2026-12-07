//! Formatação pt-BR dos números da calculadora: "." separa os milhares e
//! "," separa a parte decimal.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_has_no_sign() {
        assert_eq!(format_number(0.0), "0");
        assert_eq!(format_number(-0.0), "0");
    }

    #[test]
    fn integers_are_grouped_by_thousands() {
        assert_eq!(format_number(7.0), "7");
        assert_eq!(format_number(100.0), "100");
        assert_eq!(format_number(1000.0), "1.000");
        assert_eq!(format_number(1234567.0), "1.234.567");
        assert_eq!(format_number(-1234.0), "-1.234");
    }

    #[test]
    fn decimals_use_comma() {
        assert_eq!(format_number(1234567.891), "1.234.567,891");
        assert_eq!(format_number(-0.5), "-0,5");
        assert_eq!(format_number(0.000001), "0,000001");
    }

    #[test]
    fn results_are_rounded_to_fifteen_significant_digits() {
        assert_eq!(format_number(0.1 + 0.2), "0,3");
        assert_eq!(format_number(1.0 / 3.0), "0,333333333333333");
        assert_eq!(format_number(2.0 / 3.0), "0,666666666666667");
    }

    #[test]
    fn fifteen_integer_digits_still_fit() {
        assert_eq!(format_number(123456789012345.0), "123.456.789.012.345");
    }

    #[test]
    fn huge_and_tiny_numbers_go_scientific() {
        assert_eq!(format_number(1e15), "1e+15");
        assert_eq!(format_number(999999999999999.0 * 1000.0), "9,99999999999999e+17");
        assert_eq!(format_number(-2.5e20), "-2,5e+20");
        assert_eq!(format_number(1e-10), "0,0000000001");
        assert_eq!(format_number(1e-12), "1e-12");
        assert_eq!(format_number(1.5e-11), "1,5e-11");
    }

    #[test]
    fn entry_keeps_what_was_typed() {
        assert_eq!(format_entry("0"), "0");
        assert_eq!(format_entry("1234"), "1.234");
        assert_eq!(format_entry("1234.5"), "1.234,5");
        assert_eq!(format_entry("12."), "12,");
        assert_eq!(format_entry("0."), "0,");
        assert_eq!(format_entry("-1234.50"), "-1.234,50");
        assert_eq!(format_entry("-0."), "-0,");
    }

    #[test]
    fn sign_is_split_from_the_digits() {
        assert_eq!(split_sign("-12"), ("-", "12"));
        assert_eq!(split_sign("12"), ("", "12"));
    }
}

/// Dígitos significativos de um resultado: o que o f64 garante sem lixo de
/// arredondamento (0,1 + 0,2 aparece como 0,3).
pub const SIGNIFICANT_DIGITS: usize = 15;

/// Expoentes decimais mostrados por extenso. Fora disto, notação científica:
/// acima de 14 o número não cabe nos 15 dígitos do visor, abaixo de -10 viraria
/// uma fileira de zeros.
const PLAIN_EXPONENTS: std::ops::RangeInclusive<i32> = -10..=14;

/// Um resultado como o visor mostra: "1.234.567,891", "-0,5", "1,5e-11".
pub fn format_number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let (digits, exponent) = significant_digits(value.abs());
    let body = match PLAIN_EXPONENTS.contains(&exponent) {
        true => format_plain(&digits, exponent),
        false => format_scientific(&digits, exponent),
    };
    format!("{sign}{body}")
}

/// O número que está sendo digitado, guardado com "." decimal e sem
/// separadores ("1234.50"), como o visor mostra ("1.234,50"). Zeros e
/// vírgula no fim ficam, porque o usuário ainda está digitando.
pub fn format_entry(entry: &str) -> String {
    let (sign, unsigned) = split_sign(entry);
    match unsigned.split_once('.') {
        Some((integer, fraction)) => format!("{sign}{},{fraction}", group_thousands(integer)),
        None => format!("{sign}{}", group_thousands(unsigned)),
    }
}

/// ("-", "12") para "-12"; ("", "12") para "12".
pub fn split_sign(text: &str) -> (&str, &str) {
    match text.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", text),
    }
}

/// Os dígitos significativos de `value` (> 0), sem zeros à direita, e o seu
/// expoente decimal, já arredondados a SIGNIFICANT_DIGITS.
/// 1234.5 -> ("12345", 3).
fn significant_digits(value: f64) -> (String, i32) {
    // "{:.14e}" faz o arredondamento (inclusive o "vai um" de 9,99… para 10).
    let scientific = format!("{:.*e}", SIGNIFICANT_DIGITS - 1, value);
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((scientific.as_str(), "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let digits = digits.trim_end_matches('0').to_string();
    (digits, exponent.parse().unwrap_or(0))
}

fn format_plain(digits: &str, exponent: i32) -> String {
    if exponent < 0 {
        let zeros = "0".repeat((-exponent - 1) as usize);
        return format!("0,{zeros}{digits}");
    }
    let integer_len = exponent as usize + 1;
    if digits.len() <= integer_len {
        let padding = "0".repeat(integer_len - digits.len());
        return group_thousands(&format!("{digits}{padding}"));
    }
    let (integer, fraction) = digits.split_at(integer_len);
    format!("{},{fraction}", group_thousands(integer))
}

fn format_scientific(digits: &str, exponent: i32) -> String {
    let (first, rest) = digits.split_at(1);
    let sign = if exponent < 0 { '-' } else { '+' };
    let magnitude = exponent.abs();
    match rest.is_empty() {
        true => format!("{first}e{sign}{magnitude}"),
        false => format!("{first},{rest}e{sign}{magnitude}"),
    }
}

/// "1234567" -> "1.234.567".
fn group_thousands(digits: &str) -> String {
    let len = digits.len();
    digits.chars().enumerate().fold(String::with_capacity(len + len / 3), |mut out, (i, c)| {
        if i > 0 && (len - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
        out
    })
}

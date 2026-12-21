//! Dinheiro: sempre `i64` em centavos. Formatação pt-BR: `R$ 1.234,56`.

/// `123456` → `"R$ 1.234,56"`; `-5` → `"-R$ 0,05"`.
pub fn format_brl(cents: i64) -> String {
    let neg = cents < 0;
    let abs = cents.unsigned_abs();
    let (reais, cent) = (abs / 100, abs % 100);
    let raw = reais.to_string();
    let mut grouped = String::with_capacity(raw.len() + raw.len() / 3);
    for (i, ch) in raw.chars().enumerate() {
        if i > 0 && (raw.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    format!("{}R$ {},{:02}", if neg { "-" } else { "" }, grouped, cent)
}

/// Interpreta valores digitados em pt-BR: `"1.234,56"`, `"R$ 10"`, `"0,5"`, `"-3,20"`.
/// Pontos são separadores de milhar; vírgula é o decimal (máx. 2 casas).
pub fn parse_brl(input: &str) -> Result<i64, &'static str> {
    let s: String = input
        .trim()
        .replace("R$", "")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if s.is_empty() {
        return Err("Informe um valor.");
    }
    let (neg, s) = match s.strip_prefix('-') {
        Some(rest) => (true, rest.to_string()),
        None => (false, s),
    };
    let s = s.replace('.', "");
    let mut parts = s.splitn(2, ',');
    let int_part = parts.next().unwrap_or("");
    let frac_part = parts.next().unwrap_or("");
    if frac_part.contains(',') || frac_part.len() > 2 {
        return Err("Use no máximo duas casas decimais.");
    }
    if (int_part.is_empty() && frac_part.is_empty())
        || !int_part.chars().all(|c| c.is_ascii_digit())
        || !frac_part.chars().all(|c| c.is_ascii_digit())
    {
        return Err("Valor inválido.");
    }
    let reais: i64 = if int_part.is_empty() {
        0
    } else {
        int_part.parse().map_err(|_| "Valor muito alto.")?
    };
    let cents: i64 = match frac_part.len() {
        0 => 0,
        1 => frac_part.parse::<i64>().map_err(|_| "Valor inválido.")? * 10,
        _ => frac_part.parse().map_err(|_| "Valor inválido.")?,
    };
    let total = reais
        .checked_mul(100)
        .and_then(|v| v.checked_add(cents))
        .ok_or("Valor muito alto.")?;
    Ok(if neg { -total } else { total })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(format_brl(0), "R$ 0,00");
        assert_eq!(format_brl(5), "R$ 0,05");
        assert_eq!(format_brl(100), "R$ 1,00");
        assert_eq!(format_brl(123456), "R$ 1.234,56");
        assert_eq!(format_brl(100000000), "R$ 1.000.000,00");
        assert_eq!(format_brl(-123456), "-R$ 1.234,56");
        assert_eq!(format_brl(i64::MIN), "-R$ 92.233.720.368.547.758,08");
    }

    #[test]
    fn parses() {
        assert_eq!(parse_brl("1.234,56"), Ok(123456));
        assert_eq!(parse_brl("R$ 1.234,56"), Ok(123456));
        assert_eq!(parse_brl("10"), Ok(1000));
        assert_eq!(parse_brl("0,5"), Ok(50));
        assert_eq!(parse_brl(",99"), Ok(99));
        assert_eq!(parse_brl("-3,20"), Ok(-320));
        assert!(parse_brl("").is_err());
        assert!(parse_brl("1,234").is_err());
        assert!(parse_brl("abc").is_err());
        assert!(parse_brl("1,2,3").is_err());
        assert!(parse_brl("99999999999999999999").is_err());
    }

    #[test]
    fn roundtrip() {
        for v in [0, 1, 99, 100, 123456, 987654321] {
            assert_eq!(parse_brl(&format_brl(v)), Ok(v));
        }
    }
}

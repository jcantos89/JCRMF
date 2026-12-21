//! Numeração única de processos (Resolução CNJ 65/2008):
//! `NNNNNNN-DD.AAAA.J.TR.OOOO` — 20 dígitos.
//! DV = 98 − ((NNNNNNN AAAA J TR OOOO 00) mod 97)  (ISO 7064 MOD 97-10).

pub fn digits(input: &str) -> String {
    input.chars().filter(char::is_ascii_digit).collect()
}

fn mod97(s: &str) -> u64 {
    s.bytes()
        .fold(0u64, |acc, b| (acc * 10 + u64::from(b - b'0')) % 97)
}

/// Calcula os dois dígitos verificadores para as partes sem DV.
pub fn check_digits(seq: &str, year: &str, j: &str, tr: &str, origin: &str) -> String {
    let base = format!("{seq}{year}{j}{tr}{origin}00");
    format!("{:02}", 98 - mod97(&base))
}

pub fn is_valid(input: &str) -> bool {
    let d = digits(input);
    if d.len() != 20 {
        return false;
    }
    let (seq, dv, year, j, tr, origin) = (
        &d[0..7],
        &d[7..9],
        &d[9..13],
        &d[13..14],
        &d[14..16],
        &d[16..20],
    );
    if j == "0" {
        return false;
    }
    check_digits(seq, year, j, tr, origin) == dv
}

/// Aplica a máscara. Aceita entrada parcial (útil para máscara ao digitar).
pub fn format(input: &str) -> String {
    let d = digits(input);
    let d = &d[..d.len().min(20)];
    let seps: [(usize, char); 5] = [(7, '-'), (9, '.'), (13, '.'), (14, '.'), (16, '.')];
    let mut out = String::with_capacity(25);
    for (i, ch) in d.chars().enumerate() {
        if let Some((_, sep)) = seps.iter().find(|(pos, _)| *pos == i) {
            out.push(*sep);
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_check_digits() {
        // DV calculado à mão: 98 - (0000001 2024 8 26 0100 00 mod 97)
        let dv = check_digits("0000001", "2024", "8", "26", "0100");
        assert!(is_valid(&format!("0000001{dv}20248260100")));
    }

    #[test]
    fn validates_and_rejects_wrong_dv() {
        let dv = check_digits("1002345", "2019", "5", "02", "0001");
        assert!(is_valid(&format!("1002345-{dv}.2019.5.02.0001")));
        let bad: u8 = (dv.parse::<u8>().unwrap() + 1) % 100;
        assert!(!is_valid(&format!("1002345-{bad:02}.2019.5.02.0001")));
    }

    #[test]
    fn rejects_bad_shapes() {
        assert!(!is_valid(""));
        assert!(!is_valid("123"));
        assert!(!is_valid("0000001-00.2024.0.26.0100")); // J = 0 não existe
    }

    #[test]
    fn masks() {
        assert_eq!(format("00012345620248260100"), "0001234-56.2024.8.26.0100");
        assert_eq!(format("0001234"), "0001234");
        assert_eq!(format("00012345"), "0001234-5");
        assert_eq!(format("000123456202"), "0001234-56.202");
        assert_eq!(
            format("0001234-56.2024.8.26.0100999"),
            "0001234-56.2024.8.26.0100"
        );
    }
}

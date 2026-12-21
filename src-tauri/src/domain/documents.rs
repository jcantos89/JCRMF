//! Validação e formatação de CPF e CNPJ (com dígitos verificadores).
//!
//! CNPJ alfanumérico: a partir de julho/2026 a Receita Federal passou a emitir
//! CNPJs com letras nas 12 primeiras posições (os 2 DVs continuam numéricos).
//! O cálculo é o mesmo módulo 11, usando `valor = código ASCII − 48`
//! (assim '0'..'9' valem 0..9 e 'A'..'Z' valem 17..42).

/// Remove pontuação e normaliza para maiúsculas. Mantém só [0-9A-Z].
pub fn normalize(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

pub fn is_valid_cpf(input: &str) -> bool {
    let s = normalize(input);
    if s.len() != 11 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let d: Vec<u32> = s.bytes().map(|b| u32::from(b - b'0')).collect();
    if d.iter().all(|&x| x == d[0]) {
        return false;
    }
    let dv = |len: usize| -> u32 {
        let sum: u32 = (0..len).map(|i| d[i] * (len as u32 + 1 - i as u32)).sum();
        let r = (sum * 10) % 11;
        if r == 10 {
            0
        } else {
            r
        }
    };
    dv(9) == d[9] && dv(10) == d[10]
}

pub fn is_valid_cnpj(input: &str) -> bool {
    let s = normalize(input);
    if s.len() != 14 {
        return false;
    }
    let b = s.as_bytes();
    if !b[12].is_ascii_digit() || !b[13].is_ascii_digit() {
        return false;
    }
    let v: Vec<u32> = b.iter().map(|&c| u32::from(c) - 48).collect();
    if v.iter().all(|&x| x == v[0]) {
        return false;
    }
    const W1: [u32; 12] = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    const W2: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let dv = |w: &[u32]| -> u32 {
        let sum: u32 = w.iter().zip(&v).map(|(a, b)| a * b).sum();
        let r = sum % 11;
        if r < 2 {
            0
        } else {
            11 - r
        }
    };
    dv(&W1) == v[12] && dv(&W2) == v[13]
}

/// Valida conforme o tipo de pessoa.
pub fn is_valid_for_kind(kind: &str, input: &str) -> bool {
    match kind {
        "PF" => is_valid_cpf(input),
        "PJ" => is_valid_cnpj(input),
        _ => false,
    }
}

/// `52998224725` → `529.982.247-25`; `11222333000181` → `11.222.333/0001-81`.
/// Entradas de tamanho inesperado são devolvidas normalizadas, sem máscara.
pub fn format(input: &str) -> String {
    let s = normalize(input);
    match s.len() {
        11 => format!("{}.{}.{}-{}", &s[0..3], &s[3..6], &s[6..9], &s[9..11]),
        14 => format!(
            "{}.{}.{}/{}-{}",
            &s[0..2],
            &s[2..5],
            &s[5..8],
            &s[8..12],
            &s[12..14]
        ),
        _ => s,
    }
}

/// Completa um CPF a partir dos 9 primeiros dígitos (usado nos dados demo).
pub fn cpf_from_base(base9: &str) -> Option<String> {
    if base9.len() != 9 || !base9.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut d: Vec<u32> = base9.bytes().map(|b| u32::from(b - b'0')).collect();
    for len in [9usize, 10] {
        let sum: u32 = (0..len).map(|i| d[i] * (len as u32 + 1 - i as u32)).sum();
        let r = (sum * 10) % 11;
        d.push(if r == 10 { 0 } else { r });
    }
    Some(
        d.iter()
            .map(|x| char::from_digit(*x, 10).unwrap_or('0'))
            .collect(),
    )
}

/// Completa um CNPJ (numérico ou alfanumérico) a partir das 12 primeiras posições.
pub fn cnpj_from_base(base12: &str) -> Option<String> {
    let s = normalize(base12);
    if s.len() != 12 {
        return None;
    }
    let mut v: Vec<u32> = s.bytes().map(|c| u32::from(c) - 48).collect();
    const W: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    for len in [12usize, 13] {
        let w = &W[13 - len..];
        let r = w.iter().zip(&v).map(|(a, b)| a * b).sum::<u32>() % 11;
        v.push(if r < 2 { 0 } else { 11 - r });
    }
    let dv: String = v[12..]
        .iter()
        .map(|x| char::from_digit(*x, 10).unwrap_or('0'))
        .collect();
    Some(format!("{s}{dv}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf_valid() {
        assert!(is_valid_cpf("529.982.247-25"));
        assert!(is_valid_cpf("52998224725"));
        assert!(is_valid_cpf("111.444.777-35"));
    }

    #[test]
    fn cpf_invalid() {
        assert!(!is_valid_cpf("529.982.247-24")); // DV errado
        assert!(!is_valid_cpf("111.111.111-11")); // repetidos
        assert!(!is_valid_cpf("1234567890")); // curto
        assert!(!is_valid_cpf(""));
        assert!(!is_valid_cpf("5299822472A"));
    }

    #[test]
    fn cnpj_valid_numeric() {
        assert!(is_valid_cnpj("11.222.333/0001-81"));
        assert!(is_valid_cnpj("11222333000181"));
        assert!(is_valid_cnpj("00.000.000/0001-91")); // Banco do Brasil
    }

    #[test]
    fn cnpj_valid_alphanumeric() {
        // Exemplo oficial da Receita Federal (Nota Técnica CNPJ alfanumérico).
        assert!(is_valid_cnpj("12.ABC.345/01DE-35"));
        assert!(is_valid_cnpj("12abc34501de35"));
    }

    #[test]
    fn cnpj_invalid() {
        assert!(!is_valid_cnpj("11.222.333/0001-82"));
        assert!(!is_valid_cnpj("00.000.000/0000-00"));
        assert!(!is_valid_cnpj("12.ABC.345/01DE-3A")); // DV não numérico
        assert!(!is_valid_cnpj("1122233300018"));
    }

    #[test]
    fn generators_produce_valid_documents() {
        assert_eq!(cpf_from_base("529982247").as_deref(), Some("52998224725"));
        assert_eq!(
            cnpj_from_base("112223330001").as_deref(),
            Some("11222333000181")
        );
        assert_eq!(
            cnpj_from_base("12ABC34501DE").as_deref(),
            Some("12ABC34501DE35")
        );
        for b in ["123456789", "987654321", "000000001"] {
            assert!(is_valid_cpf(&cpf_from_base(b).unwrap()));
        }
        assert!(cpf_from_base("12").is_none());
    }

    #[test]
    fn kind_dispatch_and_format() {
        assert!(is_valid_for_kind("PF", "52998224725"));
        assert!(!is_valid_for_kind("PJ", "52998224725"));
        assert_eq!(format("52998224725"), "529.982.247-25");
        assert_eq!(format("11222333000181"), "11.222.333/0001-81");
        assert_eq!(format("123"), "123");
    }
}

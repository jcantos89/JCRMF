//! Endereço: UFs e CEP.

pub const UFS: [&str; 27] = [
    "AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS", "MT", "PA", "PB", "PE",
    "PI", "PR", "RJ", "RN", "RO", "RR", "RS", "SC", "SE", "SP", "TO",
];

pub fn is_valid_uf(s: &str) -> bool {
    UFS.contains(&s)
}

pub fn is_valid_cep(digits: &str) -> bool {
    digits.len() == 8 && digits.bytes().all(|b| b.is_ascii_digit()) && digits != "00000000"
}

/// Validação de e-mail propositalmente simples: algo@algo.algo, sem espaços.
pub fn is_plausible_email(s: &str) -> bool {
    let Some((user, domain)) = s.split_once('@') else {
        return false;
    };
    !user.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !s.chars().any(char::is_whitespace)
        && !domain.contains('@')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates() {
        assert!(is_valid_uf("SP"));
        assert!(!is_valid_uf("XX"));
        assert!(is_valid_cep("01310100"));
        assert!(!is_valid_cep("0131010"));
        assert!(is_plausible_email("ana@exemplo.com.br"));
        assert!(!is_plausible_email("ana@exemplo"));
        assert!(!is_plausible_email("ana exemplo@x.com"));
        assert!(!is_plausible_email("@x.com"));
    }
}

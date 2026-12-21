//! Taxonomia jurídica brasileira usada no app e validação de datas ISO.

use chrono::{Datelike, NaiveDate};

/// Áreas/ramos do processo. JEC e JEFAZ são os juizados especiais (cível e da Fazenda Pública).
pub const AREAS: [&str; 13] = [
    "Cível",
    "Trabalhista",
    "Criminal",
    "Tributário",
    "Família",
    "Previdenciário",
    "Empresarial",
    "Consumidor",
    "Ambiental",
    "Fazenda Pública",
    "JEC",
    "JEFAZ",
    "Administrativo",
];

/// Natureza do procedimento: judicial exige número CNJ; extrajudicial aceita protocolo livre.
pub const CASE_KINDS: [&str; 2] = ["Judicial", "Extrajudicial"];

pub const CASE_STATUSES: [&str; 4] = ["Ativo", "Suspenso", "Encerrado", "Arquivado"];

/// Tipos sugeridos de andamento (o campo aceita texto livre).
pub const EVENT_KINDS: [&str; 10] = [
    "Distribuição",
    "Despacho",
    "Decisão",
    "Sentença",
    "Audiência",
    "Petição",
    "Publicação",
    "Recurso",
    "Acordo",
    "Outro",
];

pub fn is_closed_status(s: &str) -> bool {
    matches!(s, "Encerrado" | "Arquivado")
}

/// Aceita `YYYY-MM-DD` (data de calendário real). Devolve a data normalizada.
pub fn parse_iso_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d")
        .ok()
        .filter(|d| (1900..=2200).contains(&d.year_ce().1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert!(parse_iso_date("2024-02-29").is_some());
        assert!(parse_iso_date("2023-02-29").is_none());
        assert!(parse_iso_date("29/02/2024").is_none());
        assert!(parse_iso_date("1800-01-01").is_none());
    }

    #[test]
    fn taxonomy() {
        assert!(AREAS.contains(&"Previdenciário"));
        assert!(is_closed_status("Arquivado"));
        assert!(!is_closed_status("Suspenso"));
    }
}

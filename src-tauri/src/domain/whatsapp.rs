//! Mensagens prontas para o WhatsApp (cobrança e aniversário) e o link `wa.me`.
//!
//! Funções puras: o app só abre o link; quem envia é o advogado, no WhatsApp.

use chrono::NaiveDate;

use super::money::format_brl;

/// Número no formato internacional (só dígitos, com DDI 55). `None` se não parece celular/fixo BR.
pub fn international(phone: &str) -> Option<String> {
    let d: String = phone.chars().filter(char::is_ascii_digit).collect();
    match d.len() {
        10 | 11 => Some(format!("55{d}")),
        12 | 13 if d.starts_with("55") => Some(d),
        _ => None,
    }
}

/// Percent-encoding (RFC 3986) do texto da mensagem.
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Link que abre a conversa com a mensagem pronta (app instalado ou WhatsApp Web).
pub fn link(international: &str, text: &str) -> String {
    format!("https://wa.me/{international}?text={}", encode(text))
}

/// Primeiro nome, com só a inicial maiúscula ("MARIA aparecida" → "Maria").
pub fn first_name(name: &str) -> String {
    let w = name.split_whitespace().next().unwrap_or("");
    let mut c = w.chars();
    match c.next() {
        Some(f) => f
            .to_uppercase()
            .chain(c.flat_map(char::to_lowercase))
            .collect(),
        None => String::new(),
    }
}

fn greeting(person: Option<&str>) -> String {
    match person.map(first_name).filter(|n| !n.is_empty()) {
        Some(n) => format!("Olá, {n}! Tudo bem?"),
        None => "Olá! Tudo bem?".into(),
    }
}

fn from_firm(firm: &str) -> String {
    let firm = firm.trim();
    if firm.is_empty() {
        "Aqui é do escritório de advocacia".into()
    } else if firm.to_lowercase().starts_with("escritório") {
        format!("Aqui é do {firm}")
    } else {
        format!("Aqui é do escritório {firm}")
    }
}

pub struct Charge<'a> {
    /// Pessoa a quem a mensagem se dirige (cliente PF ou administrador da PJ).
    pub person: Option<&'a str>,
    /// Razão social, quando o cliente é PJ.
    pub company: Option<&'a str>,
    pub firm: &'a str,
    pub amount_cents: i64,
    pub due: NaiveDate,
    pub description: Option<&'a str>,
    /// (parcela, total)
    pub installment: Option<(i64, i64)>,
}

/// Mensagem cordial de cobrança de um recebível em atraso.
pub fn charge_message(c: &Charge<'_>, today: NaiveDate) -> String {
    let what = match c.installment {
        Some((i, n)) if n > 1 => format!("a parcela {i}/{n}"),
        _ => "o pagamento".into(),
    };
    // "Honorários — parcela 2/3": a parcela já está no texto, não repete
    let tag = c.installment.map(|(i, n)| format!("parcela {i}/{n}"));
    let about = c
        .description
        .map(|d| match &tag {
            Some(t) => d.replace(t.as_str(), ""),
            None => d.to_string(),
        })
        .map(|d| {
            d.trim()
                .trim_end_matches(['—', '-', ',', '(', ' '])
                .trim()
                .to_string()
        })
        .filter(|d| !d.is_empty())
        .map(|d| format!(", referente a {}", d.trim_end_matches('.')))
        .unwrap_or_default();
    let of_company = c
        .company
        .map(|n| format!(" da {}", n.trim()))
        .unwrap_or_default();
    let late = (today - c.due).num_days();
    let late = match late {
        i64::MIN..=0 => String::new(),
        1 => " (1 dia de atraso)".into(),
        n => format!(" ({n} dias de atraso)"),
    };
    format!(
        "{}\n\n{}. Identificamos que {what}{of_company} no valor de {}{about}, com vencimento em {}, \
         ainda está em aberto{late}.\n\nPoderia verificar, por favor? Se o pagamento já foi feito, \
         desconsidere esta mensagem — e, se puder, envie o comprovante por aqui.\n\nObrigado!",
        greeting(c.person),
        from_firm(c.firm),
        format_brl(c.amount_cents),
        c.due.format("%d/%m/%Y"),
    )
}

/// Mensagem de feliz aniversário.
pub fn birthday_message(name: &str, firm: &str) -> String {
    let n = first_name(name);
    let firm = firm.trim();
    let sign = if firm.is_empty() {
        "Um abraço!".to_string()
    } else {
        format!("Um abraço de toda a equipe {firm}!")
    };
    format!(
        "Olá, {n}! Feliz aniversário! 🎉\n\nDesejamos a você um novo ano de vida com muita saúde, \
         paz e conquistas.\n\n{sign}"
    )
}

/// Próximo aniversário a partir de `today` (29/02 vira 28/02 em ano não bissexto) e a idade nele.
pub fn next_birthday(birth: NaiveDate, today: NaiveDate) -> Option<(NaiveDate, i32)> {
    use chrono::Datelike;
    let on = |year: i32| {
        NaiveDate::from_ymd_opt(year, birth.month(), birth.day())
            .or_else(|| NaiveDate::from_ymd_opt(year, 2, 28))
    };
    let this = on(today.year())?;
    let date = if this >= today {
        this
    } else {
        on(today.year() + 1)?
    };
    Some((date, date.year() - birth.year()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn phone_numbers() {
        assert_eq!(
            international("(11) 98765-4321").as_deref(),
            Some("5511987654321")
        );
        assert_eq!(international("1133334444").as_deref(), Some("551133334444"));
        assert_eq!(
            international("+55 11 98765-4321").as_deref(),
            Some("5511987654321")
        );
        assert_eq!(international("98765-4321"), None);
    }

    #[test]
    fn link_is_encoded() {
        assert_eq!(
            link("5511987654321", "Olá, R$ 1.000,00!\nOk"),
            "https://wa.me/5511987654321?text=Ol%C3%A1%2C%20R%24%201.000%2C00%21%0AOk"
        );
    }

    #[test]
    fn charge_text() {
        let m = charge_message(
            &Charge {
                person: Some("MARIA aparecida santos"),
                company: None,
                firm: "Silva Advogados",
                amount_cents: 150_000,
                due: d("2026-12-10"),
                description: Some("Honorários — ação trabalhista. — parcela 2/6"),
                installment: Some((2, 6)),
            },
            d("2026-12-15"),
        );
        assert!(m.starts_with("Olá, Maria! Tudo bem?"), "{m}");
        assert!(m.contains("Aqui é do escritório Silva Advogados."));
        assert!(m.contains("a parcela 2/6 no valor de R$ 1.500,00, referente a Honorários — ação trabalhista, com vencimento em 10/12/2026"));
        assert!(m.contains("(5 dias de atraso)"));

        let pj = charge_message(
            &Charge {
                person: None,
                company: Some("Acme Ltda"),
                firm: "",
                amount_cents: 100,
                due: d("2026-12-14"),
                description: None,
                installment: None,
            },
            d("2026-12-15"),
        );
        assert!(pj.starts_with("Olá! Tudo bem?\n\nAqui é do escritório de advocacia."));
        assert_eq!(from_firm("Escritório Souza"), "Aqui é do Escritório Souza");
        assert!(pj.contains(
            "o pagamento da Acme Ltda no valor de R$ 1,00, com vencimento em 14/12/2026"
        ));
        assert!(pj.contains("(1 dia de atraso)"));
    }

    #[test]
    fn birthdays() {
        assert_eq!(
            next_birthday(d("1980-03-05"), d("2026-03-05")),
            Some((d("2026-03-05"), 46))
        );
        assert_eq!(
            next_birthday(d("1980-01-02"), d("2026-12-30")),
            Some((d("2027-01-02"), 47))
        );
        assert_eq!(
            next_birthday(d("2000-02-29"), d("2026-02-01")),
            Some((d("2026-02-28"), 26))
        );
        assert!(birthday_message("joão pedro", "Silva Advogados")
            .starts_with("Olá, João! Feliz aniversário!"));
    }
}

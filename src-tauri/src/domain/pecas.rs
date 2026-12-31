//! Textos prontos para colar: procuração e declaração de hipossuficiência.
//!
//! Funções puras: recebem a qualificação já montada (ver [`super::qualification`]), o local
//! e a data, e devolvem o texto final com concordância de gênero e número.

use chrono::{Datelike, NaiveDate};

/// Poderes que o advogado marca na procuração: (chave gravada, rótulo, texto na procuração).
/// "foro" e "extra" compõem a cláusula geral; os demais são poderes especiais (CPC art. 105).
pub const POWERS: [(&str, &str, &str); 13] = [
    ("foro", "Foro em geral (ad judicia)", ""),
    ("extra", "Extrajudicial (et extra)", ""),
    (
        "substabelecer",
        "Substabelecer",
        "substabelecer, com ou sem reserva de poderes",
    ),
    ("receber_citacao", "Receber citação", "receber citação"),
    ("confessar", "Confessar", "confessar"),
    (
        "reconhecer",
        "Reconhecer a procedência do pedido",
        "reconhecer a procedência do pedido",
    ),
    ("transigir", "Transigir", "transigir"),
    ("desistir", "Desistir", "desistir"),
    (
        "renunciar",
        "Renunciar ao direito",
        "renunciar ao direito sobre o qual se funda a ação",
    ),
    (
        "quitar",
        "Receber e dar quitação",
        "receber valores e dar quitação",
    ),
    ("compromisso", "Firmar compromisso", "firmar compromisso"),
    (
        "alvaras",
        "Levantar alvarás",
        "levantar alvarás e requisições de pagamento",
    ),
    (
        "hipossuficiencia",
        "Declarar hipossuficiência",
        "assinar declaração de hipossuficiência econômica",
    ),
];

pub fn is_power(key: &str) -> bool {
    POWERS.iter().any(|(k, _, _)| *k == key)
}

const MONTHS: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

/// "21 de dezembro de 2026" (dia 1 vira "1º").
pub fn long_date(d: NaiveDate) -> String {
    let day = if d.day() == 1 {
        "1º".to_string()
    } else {
        d.day().to_string()
    };
    format!("{day} de {} de {}", MONTHS[d.month0() as usize], d.year())
}

/// "São Paulo/SP, 21 de dezembro de 2026." — sem cidade, deixa um espaço para preencher.
pub fn place_and_date(city: Option<&str>, state: Option<&str>, date: NaiveDate) -> String {
    let city = city.map(str::trim).filter(|s| !s.is_empty());
    let state = state.map(str::trim).filter(|s| s.len() == 2);
    let place = match (city, state) {
        (Some(c), Some(uf)) => format!("{c}/{}", uf.to_uppercase()),
        (Some(c), None) => c.to_string(),
        _ => "____________________".to_string(),
    };
    format!("{place}, {}.", long_date(date))
}

/// "a, b e c"; com vírgula dentro de algum item, separa por ponto e vírgula: "a, x; b; e c".
fn join_pt(items: &[&str]) -> String {
    let sep = if items.iter().any(|i| i.contains(',')) {
        "; "
    } else {
        ", "
    };
    match items {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] if sep == "; " => format!("{}; e {last}", rest.join(sep)),
        [rest @ .., last] => format!("{} e {last}", rest.join(sep)),
    }
}

fn signature(name: &str) -> String {
    let name = name.trim().to_uppercase();
    let line = "_".repeat(name.chars().count().clamp(30, 60));
    format!("{line}\n{name}")
}

/// Assinatura da parte; PJ assina pelo administrador ("p.p. Fulano — administrador").
fn grantor_signature(g: &Grantor<'_>) -> String {
    let mut s = signature(g.name);
    if g.kind == "PJ" {
        if let Some(r) = g.signer.map(str::trim).filter(|r| !r.is_empty()) {
            s.push_str(&format!("\np.p. {r}"));
        }
    }
    s
}

pub struct Grantor<'a> {
    pub name: &'a str,
    /// "PF" | "PJ"
    pub kind: &'a str,
    /// "M" | "F" (só PF)
    pub sex: Option<&'a str>,
    /// Qualificação completa, terminada em ponto.
    pub qualification: &'a str,
    /// Só PJ: "Nome — cargo" de quem assina pela empresa.
    pub signer: Option<&'a str>,
}

pub struct Grantee<'a> {
    pub sex: Option<&'a str>,
    pub qualification: &'a str,
}

/// Forma pelo sexo ("M"/"F"); sem sexo, a forma dupla dada.
fn pick(sex: Option<&str>, m: &str, f: &str, both: &str) -> String {
    match sex {
        Some("M") => m,
        Some("F") => f,
        _ => both,
    }
    .to_string()
}

/// Sexo gramatical da parte: PJ é feminino ("a outorgante"); PF segue o cadastro.
fn grantor_sex<'a>(g: &Grantor<'a>) -> Option<&'a str> {
    if g.kind == "PJ" {
        Some("F")
    } else {
        g.sex.filter(|s| *s == "M" || *s == "F")
    }
}

pub fn power_of_attorney(
    grantor: &Grantor<'_>,
    grantees: &[Grantee<'_>],
    powers: &[String],
    special: Option<&str>,
    place_date: &str,
) -> String {
    let gs = grantor_sex(grantor);
    let has = |k: &str| powers.iter().any(|p| p == k);
    let plural = grantees.len() > 1;
    let all_f = !grantees.is_empty() && grantees.iter().all(|x| x.sex == Some("F"));
    let one = grantees.first().and_then(|x| x.sex);
    // plural: feminino só se todas forem mulheres
    let pl = |m: &str, f: &str, both: &str| {
        if plural {
            if all_f {
                format!("{f}s")
            } else {
                format!("{m}s")
            }
        } else {
            pick(one, m, f, both)
        }
    };
    let o_outorgante = pick(gs, "o outorgante", "a outorgante", "o(a) outorgante");
    let label_grantee = pl("outorgado", "outorgada", "outorgado(a)").to_uppercase();
    let procurador = if plural {
        if all_f {
            "suas bastantes procuradoras".to_string()
        } else {
            "seus bastantes procuradores".to_string()
        }
    } else {
        pick(
            one,
            "seu bastante procurador",
            "sua bastante procuradora",
            "seu(sua) bastante procurador(a)",
        )
    };
    let o_outorgado = if plural {
        if all_f {
            "as outorgadas".to_string()
        } else {
            "os outorgados".to_string()
        }
    } else {
        pick(one, "o outorgado", "a outorgada", "o(a) outorgado(a)")
    };
    let qualificado = pl("qualificado", "qualificada", "qualificado(a)");
    let lhe = if plural { "lhes" } else { "lhe" };
    let lo = pick(gs, "lo", "la", "lo(a)");

    let mut text = String::from("PROCURAÇÃO\n\n");
    text.push_str(&format!("OUTORGANTE: {}\n\n", grantor.qualification.trim()));
    let quals: Vec<&str> = grantees.iter().map(|x| x.qualification.trim()).collect();
    text.push_str(&format!("{label_grantee}: {}\n\n", quals.join("\n\n")));

    let mut body = format!(
        "PODERES: Por este instrumento particular de mandato, {o_outorgante} nomeia e constitui {procurador} \
         {o_outorgado} acima {qualificado}"
    );
    let foro = has("foro");
    let extra = has("extra");
    let clause = match (foro, extra) {
        (true, true) => Some("a cláusula ad judicia et extra"),
        (true, false) => Some("a cláusula ad judicia"),
        (false, true) => Some("poderes para atuar extrajudicialmente"),
        (false, false) => None,
    };
    if let Some(c) = clause {
        body.push_str(&format!(", a quem confere {c}"));
        if foro {
            body.push_str(&format!(
                ", para o foro em geral, podendo representar {o_outorgante} em qualquer juízo, instância \
                 ou tribunal, propor contra quem de direito as ações competentes e defendê-{lo} nas \
                 contrárias, seguindo umas e outras até final decisão, usando os recursos legais e \
                 acompanhando-os"
            ));
        }
        if extra {
            body.push_str(&format!(
                "{}representá-{lo} perante repartições públicas federais, estaduais e municipais, \
                 autarquias, cartórios, instituições financeiras e particulares em geral",
                if foro { ", bem como " } else { ", podendo " }
            ));
        }
        body.push_str(", praticando todos os atos necessários ao fiel cumprimento deste mandato");
    }
    body.push('.');
    let specials: Vec<&str> = POWERS
        .iter()
        .filter(|(k, _, t)| !t.is_empty() && has(k))
        .map(|(_, _, t)| *t)
        .collect();
    if !specials.is_empty() {
        body.push_str(&format!(
            " Confere-{lhe}, ainda, poderes especiais para {}.",
            join_pt(&specials)
        ));
    }
    if let Some(s) = special.map(str::trim).filter(|s| !s.is_empty()) {
        let s = s.trim_end_matches('.');
        body.push_str(&format!(" Poderes específicos: {s}."));
    }
    text.push_str(&body);
    text.push_str(&format!(
        "\n\n{place_date}\n\n\n{}",
        grantor_signature(grantor)
    ));
    text
}

pub fn hardship_declaration(grantor: &Grantor<'_>, place_date: &str) -> String {
    let gs = grantor_sex(grantor);
    let pj = grantor.kind == "PJ";
    let qual = grantor.qualification.trim().trim_end_matches('.');
    let sustento = if pj {
        "sem prejuízo da manutenção de suas atividades"
    } else {
        "sem prejuízo do próprio sustento e do de sua família"
    };
    format!(
        "DECLARAÇÃO DE HIPOSSUFICIÊNCIA ECONÔMICA\n\n\
         {qual}, DECLARA, para os fins do art. 5º, LXXIV, da Constituição Federal, dos arts. 98 e 99 \
         do Código de Processo Civil e da Lei n.º 7.115/1983, que não possui condições de arcar com as \
         custas e despesas processuais e com os honorários advocatícios {sustento}, razão pela qual \
         requer os benefícios da gratuidade da justiça.\n\n\
         Declara, ainda, estar ciente de que a falsidade desta declaração sujeita {} às sanções \
         civis, administrativas e criminais previstas em lei.\n\n\
         {place_date}\n\n\n{}",
        pick(gs, "o declarante", "a declarante", "o(a) declarante"),
        grantor_signature(grantor)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    const MARIA: Grantor<'static> = Grantor {
        name: "Maria Aparecida Santos",
        kind: "PF",
        sex: Some("F"),
        signer: None,
        qualification: "Maria Aparecida Santos, brasileira, casada, professora, inscrita no CPF n.º 529.982.247-25.",
    };
    const HELENA: Grantee<'static> = Grantee {
        sex: Some("F"),
        qualification:
            "Helena Duarte Carvalho, brasileira, casada, inscrita na OAB n.º 245.118/SP.",
    };
    const RAFAEL: Grantee<'static> = Grantee {
        sex: Some("M"),
        qualification:
            "Rafael Moreira Lopes, brasileiro, solteiro, inscrito na OAB n.º 312.907/SP.",
    };

    fn keys(k: &[&str]) -> Vec<String> {
        k.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn dates_and_places() {
        assert_eq!(long_date(d("2026-12-21")), "21 de dezembro de 2026");
        assert_eq!(long_date(d("2027-03-01")), "1º de março de 2027");
        assert_eq!(
            place_and_date(Some("São Paulo"), Some("sp"), d("2026-12-21")),
            "São Paulo/SP, 21 de dezembro de 2026."
        );
        assert_eq!(
            place_and_date(Some(" Campinas "), None, d("2026-12-21")),
            "Campinas, 21 de dezembro de 2026."
        );
        assert!(place_and_date(None, Some("SP"), d("2026-12-21")).starts_with("____"));
        assert_eq!(join_pt(&["a", "b", "c"]), "a, b e c");
        assert_eq!(join_pt(&["a, x", "b", "c"]), "a, x; b; e c");
        assert!(POWERS.iter().all(|(k, _, _)| is_power(k)));
        assert!(!is_power("vender"));
    }

    #[test]
    fn power_of_attorney_single_female() {
        let t = power_of_attorney(
            &MARIA,
            &[HELENA],
            &keys(&["foro", "extra", "transigir", "receber_citacao", "quitar"]),
            Some("representação perante o INSS."),
            "São Paulo/SP, 21 de dezembro de 2026.",
        );
        assert!(t.starts_with("PROCURAÇÃO\n\nOUTORGANTE: Maria Aparecida Santos, brasileira"));
        assert!(t.contains("OUTORGADA: Helena Duarte Carvalho"));
        assert!(t.contains("a outorgante nomeia e constitui sua bastante procuradora a outorgada acima qualificada"));
        assert!(t.contains("a cláusula ad judicia et extra, para o foro em geral"));
        assert!(t.contains("defendê-la nas contrárias"));
        assert!(t.contains(", bem como representá-la perante repartições públicas"));
        // ordem fixa da lista, não a da marcação
        assert!(t.contains(
            "Confere-lhe, ainda, poderes especiais para receber citação, transigir e receber valores e dar quitação."
        ));
        assert!(t.contains("Poderes específicos: representação perante o INSS."));
        assert!(t.contains("São Paulo/SP, 21 de dezembro de 2026.\n\n\n_____"));
        assert!(t.ends_with("\nMARIA APARECIDA SANTOS"));
    }

    #[test]
    fn power_of_attorney_plural_and_company() {
        let acme = Grantor {
            name: "Acme Ltda",
            kind: "PJ",
            sex: None,
            qualification: "Acme Ltda, pessoa jurídica de direito privado.",
            signer: Some("José Rocha — sócio-administrador"),
        };
        let t = power_of_attorney(
            &acme,
            &[HELENA, RAFAEL],
            &keys(&["foro"]),
            None,
            "X, 1º de março de 2027.",
        );
        assert!(t.contains("OUTORGADOS: Helena Duarte Carvalho"));
        assert!(t.contains("\n\nRafael Moreira Lopes"));
        assert!(t.contains("a outorgante nomeia e constitui seus bastantes procuradores os outorgados acima qualificados"));
        assert!(t.contains("a cláusula ad judicia, para o foro em geral"));
        assert!(!t.contains("repartições"));
        assert!(!t.contains("poderes especiais"));
        assert!(!t.contains("Poderes específicos"));
        assert!(
            t.ends_with("ACME LTDA\np.p. José Rocha — sócio-administrador"),
            "{t}"
        );

        let only_extra = power_of_attorney(&MARIA, &[RAFAEL], &keys(&["extra"]), None, "X.");
        assert!(only_extra.contains("OUTORGADO: Rafael"));
        assert!(only_extra.contains("seu bastante procurador o outorgado acima qualificado, a quem confere poderes para atuar extrajudicialmente, podendo representá-la"));

        let unknown = Grantor { sex: None, ..MARIA };
        let t = power_of_attorney(
            &unknown,
            &[Grantee {
                sex: None,
                qualification: "Fulano.",
            }],
            &keys(&["foro"]),
            None,
            "X.",
        );
        assert!(t.contains("o(a) outorgante nomeia e constitui seu(sua) bastante procurador(a) o(a) outorgado(a) acima qualificado(a)"));
    }

    #[test]
    fn hardship() {
        let t = hardship_declaration(&MARIA, "São Paulo/SP, 21 de dezembro de 2026.");
        assert!(t.starts_with(
            "DECLARAÇÃO DE HIPOSSUFICIÊNCIA ECONÔMICA\n\nMaria Aparecida Santos, brasileira"
        ));
        assert!(t.contains("529.982.247-25, DECLARA, para os fins do art. 5º, LXXIV"));
        assert!(t.contains("sem prejuízo do próprio sustento e do de sua família"));
        assert!(t.contains("sujeita a declarante às sanções"));
        assert!(t.ends_with("MARIA APARECIDA SANTOS"));
        let pj = Grantor {
            kind: "PJ",
            sex: None,
            ..MARIA
        };
        assert!(hardship_declaration(&pj, "X.").contains("manutenção de suas atividades"));
    }
}

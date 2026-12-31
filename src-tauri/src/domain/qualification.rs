//! Qualificação das partes para peças processuais, com concordância de gênero.
//!
//! Funções puras: recebem os dados já gravados e devolvem o texto pronto e a lista
//! do que faltou (para o app avisar). Campos ausentes são omitidos do texto.

use super::documents;

/// Estado civil: chave gravada no banco → (masculino, feminino).
pub const MARITAL: [(&str, &str, &str); 6] = [
    ("solteiro", "solteiro", "solteira"),
    ("casado", "casado", "casada"),
    ("divorciado", "divorciado", "divorciada"),
    ("viuvo", "viúvo", "viúva"),
    (
        "separado",
        "separado judicialmente",
        "separada judicialmente",
    ),
    ("uniao_estavel", "em união estável", "em união estável"),
];

pub fn is_marital_key(k: &str) -> bool {
    MARITAL.iter().any(|(key, _, _)| *key == k)
}

/// Escolhe a forma pelo sexo ("M"/"F"); sem sexo, usa a forma dupla "inscrito(a)".
fn g(sex: Option<&str>, m: &str, f: &str) -> String {
    match sex {
        Some("M") => m.to_string(),
        Some("F") => f.to_string(),
        _ if m == f => m.to_string(),
        _ => format!("{m}({})", f.strip_prefix(common_prefix(m, f)).unwrap_or(f)),
    }
}

fn common_prefix<'a>(a: &'a str, b: &str) -> &'a str {
    let n = a
        .char_indices()
        .zip(b.chars())
        .take_while(|((_, x), y)| x == y)
        .last()
        .map(|((i, c), _)| i + c.len_utf8())
        .unwrap_or(0);
    &a[..n]
}

pub fn marital_label(key: &str, sex: Option<&str>) -> Option<String> {
    MARITAL.iter().find(|(k, _, _)| *k == key).map(|(_, m, f)| {
        // "separado judicialmente": flexiona só a primeira palavra
        match (m.split_once(' '), f.split_once(' ')) {
            (Some((m1, rest)), Some((f1, rest2))) if rest == rest2 => {
                format!("{} {rest}", g(sex, m1, f1))
            }
            _ => g(sex, m, f),
        }
    })
}

/// Flexiona a nacionalidade (gravada no masculino) para o feminino:
/// brasileiro → brasileira, português → portuguesa, alemão → alemã, espanhol → espanhola.
pub fn nationality(nat: &str, sex: Option<&str>) -> String {
    let nat = nat.trim().to_lowercase();
    let fem = if let Some(base) = nat.strip_suffix("ês") {
        format!("{base}esa")
    } else if let Some(base) = nat.strip_suffix("ão") {
        format!("{base}ã")
    } else if let Some(base) = nat.strip_suffix('o') {
        format!("{base}a")
    } else if nat.ends_with("ol") {
        format!("{nat}a")
    } else {
        nat.clone() // belga, canadense, israelense… são invariáveis
    };
    g(sex, &nat, &fem)
}

/// "na Rua…", "no Largo…": artigo conforme o tipo de logradouro.
fn locative(address: &str) -> &'static str {
    let first = address
        .split(|c: char| c.is_whitespace() || c == '.' || c == ',')
        .next()
        .unwrap_or("")
        .to_lowercase();
    const MASC: [&str; 10] = [
        "largo",
        "beco",
        "parque",
        "conjunto",
        "setor",
        "sítio",
        "loteamento",
        "núcleo",
        "lote",
        "condomínio",
    ];
    if MASC.contains(&first.as_str()) {
        "no"
    } else {
        "na"
    }
}

fn format_cep(c: &str) -> String {
    if c.len() == 8 {
        format!("{}-{}", &c[..5], &c[5..])
    } else {
        c.to_string()
    }
}

pub fn format_phone(p: &str) -> String {
    let d: String = p.chars().filter(char::is_ascii_digit).collect();
    let d = d.strip_prefix("55").filter(|r| r.len() >= 10).unwrap_or(&d);
    match d.len() {
        11 => format!("({}) {}-{}", &d[..2], &d[2..7], &d[7..]),
        10 => format!("({}) {}-{}", &d[..2], &d[2..6], &d[6..]),
        _ => d.to_string(),
    }
}

/// Endereço completo: "Rua X, 123, São Paulo/SP, CEP 01234-567".
pub fn full_address(
    address: Option<&str>,
    city: Option<&str>,
    state: Option<&str>,
    cep: Option<&str>,
) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(a) = address.map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(a.trim_end_matches([',', '.']).to_string());
    }
    match (
        city.map(str::trim).filter(|s| !s.is_empty()),
        state.filter(|s| !s.is_empty()),
    ) {
        (Some(c), Some(uf)) => parts.push(format!("{c}/{uf}")),
        (Some(c), None) => parts.push(c.to_string()),
        (None, Some(uf)) => parts.push(uf.to_string()),
        (None, None) => {}
    }
    if let Some(c) = cep.filter(|s| !s.is_empty()) {
        parts.push(format!("CEP {}", format_cep(c)));
    }
    (!parts.is_empty()).then(|| parts.join(", "))
}

#[derive(Debug, Default, Clone)]
pub struct Party<'a> {
    pub kind: &'a str, // "PF" | "PJ"
    pub name: &'a str,
    pub sex: Option<&'a str>,
    pub nationality: Option<&'a str>,
    pub marital_status: Option<&'a str>,
    pub profession: Option<&'a str>,
    pub document: Option<&'a str>,
    pub rg: Option<&'a str>,
    pub rg_issuer: Option<&'a str>,
    pub address: Option<String>,
    pub email: Option<&'a str>,
    pub phone: Option<&'a str>,
    /// Só PJ: administrador / representante legal que assina pela empresa (pessoa física).
    pub representative: Option<Box<Party<'a>>>,
    /// Só PJ: cargo do representante ("sócio-administrador"); vazio = "administrador(a)".
    pub rep_role: Option<&'a str>,
}

#[derive(Debug, serde::Serialize, PartialEq, Eq)]
pub struct Qualification {
    pub text: String,
    /// Campos que faltaram (em pt-BR, para o aviso).
    pub missing: Vec<String>,
}

fn present(v: Option<&str>) -> Option<&str> {
    v.map(str::trim).filter(|s| !s.is_empty())
}

/// Qualificação do cliente. Pessoa física:
/// "{Nome}, {nacionalidade}, {estado civil}, {profissão}, inscrito no CPF n.º …, portador do RG n.º … {órgão},
/// residente e domiciliado na {endereço}, endereço eletrônico {e-mail}, telefone {telefone}."
pub fn client(p: &Party<'_>) -> Qualification {
    let mut out: Vec<String> = vec![p.name.trim().to_string()];
    let mut missing: Vec<String> = Vec::new();

    if p.kind == "PJ" {
        out.push("pessoa jurídica de direito privado".into());
        match present(p.document) {
            Some(d) => out.push(format!(
                "inscrita no CNPJ sob o n.º {}",
                documents::format(d)
            )),
            None => missing.push("CNPJ".into()),
        }
        match p.address.as_deref() {
            Some(a) => out.push(format!("com sede {} {a}", locative(a))),
            None => missing.push("endereço".into()),
        }
    } else {
        person_parts(p, &mut out, &mut missing);
    }
    match present(p.email) {
        Some(e) => out.push(format!("endereço eletrônico {e}")),
        None => missing.push("e-mail".into()),
    }
    match present(p.phone) {
        Some(t) => out.push(format!("telefone {}", format_phone(t))),
        None => missing.push("telefone".into()),
    }
    if p.kind == "PJ" {
        match p.representative.as_deref() {
            Some(r) => {
                let rs = r.sex.filter(|s| *s == "M" || *s == "F");
                let role = present(p.rep_role)
                    .map(str::to_string)
                    .unwrap_or_else(|| g(rs, "administrador", "administradora"));
                let mut rep: Vec<String> = vec![r.name.trim().to_string()];
                let mut rep_missing = Vec::new();
                person_parts(r, &mut rep, &mut rep_missing);
                out.push(format!(
                    "neste ato representada por {} {role}, {}",
                    match rs {
                        Some("F") => "sua",
                        Some(_) => "seu",
                        None => "seu(sua)",
                    },
                    rep.join(", ")
                ));
                missing.extend(
                    rep_missing
                        .into_iter()
                        .map(|m| format!("{m} do administrador")),
                );
            }
            None => missing.push("administrador (quem assina pela empresa)".into()),
        }
    }
    Qualification {
        text: format!("{}.", out.join(", ")),
        missing,
    }
}

/// Dados de pessoa física (nacionalidade … endereço), sem nome, e-mail e telefone.
fn person_parts(p: &Party<'_>, out: &mut Vec<String>, missing: &mut Vec<String>) {
    let sex = p.sex.filter(|s| *s == "M" || *s == "F");
    if sex.is_none() {
        missing.push("sexo".into());
    }
    match present(p.nationality) {
        Some(n) => out.push(nationality(n, sex)),
        None => missing.push("nacionalidade".into()),
    }
    match present(p.marital_status).and_then(|k| marital_label(k, sex)) {
        Some(m) => out.push(m),
        None => missing.push("estado civil".into()),
    }
    match present(p.profession) {
        Some(pr) => out.push(pr.to_string()),
        None => missing.push("profissão".into()),
    }
    match present(p.document) {
        Some(d) => out.push(format!(
            "{} no CPF n.º {}",
            g(sex, "inscrito", "inscrita"),
            documents::format(d)
        )),
        None => missing.push("CPF".into()),
    }
    match present(p.rg) {
        Some(rg) => {
            let issuer = present(p.rg_issuer)
                .map(|i| format!(" {}", i.to_uppercase()))
                .unwrap_or_default();
            if issuer.is_empty() {
                missing.push("órgão emissor do RG".into());
            }
            out.push(format!(
                "{} do RG n.º {rg}{issuer}",
                g(sex, "portador", "portadora")
            ));
        }
        None => missing.push("RG".into()),
    }
    match p.address.as_deref() {
        Some(a) => out.push(format!(
            "residente e {} {} {a}",
            g(sex, "domiciliado", "domiciliada"),
            locative(a)
        )),
        None => missing.push("endereço".into()),
    }
}

pub struct LawyerParty<'a> {
    pub name: &'a str,
    pub sex: Option<&'a str>,
    pub marital_status: Option<&'a str>,
    pub oab: Option<&'a str>,
    pub oab_uf: Option<&'a str>,
    pub office_address: Option<&'a str>,
    pub email: Option<&'a str>,
}

/// "{Nome}, brasileiro, {estado civil}, inscrito na OAB n.º {OAB}/{UF}, com endereço profissional na
/// {endereço}, endereço eletrônico {e-mail}, onde recebe intimações."
pub fn lawyer(l: &LawyerParty<'_>) -> Qualification {
    let sex = l.sex.filter(|s| *s == "M" || *s == "F");
    let mut out: Vec<String> = vec![
        l.name.trim().to_string(),
        g(sex, "brasileiro", "brasileira"),
    ];
    let mut missing: Vec<String> = Vec::new();
    if sex.is_none() {
        missing.push("sexo".into());
    }
    match present(l.marital_status).and_then(|k| marital_label(k, sex)) {
        Some(m) => out.push(m),
        None => missing.push("estado civil".into()),
    }
    match (present(l.oab), present(l.oab_uf)) {
        (Some(n), Some(uf)) => out.push(format!(
            "{} na OAB n.º {n}/{}",
            g(sex, "inscrito", "inscrita"),
            uf.to_uppercase()
        )),
        _ => missing.push("OAB/UF".into()),
    }
    match present(l.office_address) {
        Some(a) => {
            let a = a.trim_end_matches([',', '.']);
            out.push(format!("com endereço profissional {} {a}", locative(a)))
        }
        None => missing.push("endereço do escritório".into()),
    }
    match present(l.email) {
        Some(e) => out.push(format!("endereço eletrônico {e}, onde recebe intimações")),
        None => missing.push("e-mail".into()),
    }
    Qualification {
        text: format!("{}.", out.join(", ")),
        missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn maria() -> Party<'static> {
        Party {
            kind: "PF",
            name: "Maria Aparecida Santos",
            sex: Some("F"),
            nationality: Some("brasileiro"),
            marital_status: Some("casado"),
            profession: Some("professora"),
            document: Some("52998224725"),
            rg: Some("12.345.678-9"),
            rg_issuer: Some("ssp/sp"),
            address: full_address(
                Some("Rua das Flores, 123, Centro"),
                Some("São Paulo"),
                Some("SP"),
                Some("01234567"),
            ),
            email: Some("maria@exemplo.com.br"),
            phone: Some("11987654321"),
            ..Default::default()
        }
    }

    #[test]
    fn company_with_administrator() {
        let mut rep = maria();
        rep.email = None;
        rep.phone = None;
        let acme = Party {
            kind: "PJ",
            name: "Acme Comércio Ltda",
            document: Some("11222333000181"),
            address: Some("Av. Paulista, 1000, São Paulo/SP".into()),
            email: Some("contato@acme.com.br"),
            phone: Some("1133334444"),
            representative: Some(Box::new(rep)),
            rep_role: Some("sócia-administradora"),
            ..Default::default()
        };
        let q = client(&acme);
        assert_eq!(
            q.text,
            "Acme Comércio Ltda, pessoa jurídica de direito privado, inscrita no CNPJ sob o n.º 11.222.333/0001-81, \
             com sede na Av. Paulista, 1000, São Paulo/SP, endereço eletrônico contato@acme.com.br, \
             telefone (11) 3333-4444, neste ato representada por sua sócia-administradora, Maria Aparecida Santos, \
             brasileira, casada, professora, inscrita no CPF n.º 529.982.247-25, portadora do RG n.º 12.345.678-9 \
             SSP/SP, residente e domiciliada na Rua das Flores, 123, Centro, São Paulo/SP, CEP 01234-567."
        );
        assert!(q.missing.is_empty(), "{:?}", q.missing);

        let mut bare = Party {
            representative: None,
            ..acme.clone()
        };
        bare.rep_role = None;
        let q = client(&bare);
        assert!(q.missing.iter().any(|m| m.starts_with("administrador")));

        let mut half = maria();
        half.profession = None;
        half.sex = Some("M");
        let q = client(&Party {
            representative: Some(Box::new(half)),
            rep_role: None,
            ..acme
        });
        assert!(q.text.contains("representada por seu administrador, Maria"));
        assert_eq!(q.missing, vec!["profissão do administrador"]);
    }

    #[test]
    fn feminine_client() {
        let q = client(&maria());
        assert_eq!(
            q.text,
            "Maria Aparecida Santos, brasileira, casada, professora, inscrita no CPF n.º 529.982.247-25, \
             portadora do RG n.º 12.345.678-9 SSP/SP, residente e domiciliada na Rua das Flores, 123, Centro, \
             São Paulo/SP, CEP 01234-567, endereço eletrônico maria@exemplo.com.br, telefone (11) 98765-4321."
        );
        assert!(q.missing.is_empty());
    }

    #[test]
    fn masculine_client_and_missing_fields() {
        let mut p = maria();
        p.name = "João Pedro Oliveira";
        p.sex = Some("M");
        p.nationality = Some("português");
        p.marital_status = Some("viuvo");
        p.profession = Some("engenheiro");
        p.rg = None;
        p.email = None;
        p.address = full_address(
            Some("Largo do Arouche, 10"),
            Some("São Paulo"),
            Some("SP"),
            None,
        );
        let q = client(&p);
        assert_eq!(
            q.text,
            "João Pedro Oliveira, português, viúvo, engenheiro, inscrito no CPF n.º 529.982.247-25, \
             residente e domiciliado no Largo do Arouche, 10, São Paulo/SP, telefone (11) 98765-4321."
        );
        assert_eq!(q.missing, vec!["RG", "e-mail"]);
    }

    #[test]
    fn unknown_sex_uses_double_form() {
        let mut p = maria();
        p.sex = None;
        let q = client(&p);
        assert!(q
            .text
            .contains("brasileiro(a), casado(a), professora, inscrito(a) no CPF"));
        assert!(q.text.contains("portador(a) do RG") && q.text.contains("domiciliado(a) na"));
        assert_eq!(q.missing, vec!["sexo"]);
    }

    #[test]
    fn company_client() {
        let p = Party {
            kind: "PJ",
            name: "Padaria Pão Dourado Ltda",
            document: Some("11222333000181"),
            address: full_address(
                Some("Av. Paulista, 1000"),
                Some("São Paulo"),
                Some("SP"),
                None,
            ),
            email: Some("contato@padaria.com.br"),
            phone: Some("1133334444"),
            ..Default::default()
        };
        assert_eq!(
            client(&p).text,
            "Padaria Pão Dourado Ltda, pessoa jurídica de direito privado, inscrita no CNPJ sob o n.º \
             11.222.333/0001-81, com sede na Av. Paulista, 1000, São Paulo/SP, endereço eletrônico \
             contato@padaria.com.br, telefone (11) 3333-4444."
        );
    }

    #[test]
    fn nationalities() {
        let f = Some("F");
        assert_eq!(nationality("Brasileiro", f), "brasileira");
        assert_eq!(nationality("português", f), "portuguesa");
        assert_eq!(nationality("alemão", f), "alemã");
        assert_eq!(nationality("espanhol", f), "espanhola");
        assert_eq!(nationality("belga", f), "belga");
        assert_eq!(nationality("japonês", Some("M")), "japonês");
        assert_eq!(nationality("japonês", None), "japonês(esa)");
    }

    #[test]
    fn lawyer_text() {
        let l = LawyerParty {
            name: "Helena Duarte Carvalho",
            sex: Some("F"),
            marital_status: Some("solteiro"),
            oab: Some("245.118"),
            oab_uf: Some("sp"),
            office_address: Some(
                "Rua Boa Vista, 254, 9º andar, Centro, São Paulo/SP, CEP 01014-000.",
            ),
            email: Some("helena@exemplo.adv.br"),
        };
        let q = lawyer(&l);
        assert_eq!(
            q.text,
            "Helena Duarte Carvalho, brasileira, solteira, inscrita na OAB n.º 245.118/SP, com endereço \
             profissional na Rua Boa Vista, 254, 9º andar, Centro, São Paulo/SP, CEP 01014-000, endereço \
             eletrônico helena@exemplo.adv.br, onde recebe intimações."
        );
        assert!(q.missing.is_empty());
        let m = lawyer(&LawyerParty {
            sex: Some("M"),
            ..l
        });
        assert!(m
            .text
            .starts_with("Helena Duarte Carvalho, brasileiro, solteiro, inscrito na OAB"));
    }

    #[test]
    fn marital_forms() {
        assert_eq!(
            marital_label("separado", Some("F")).unwrap(),
            "separada judicialmente"
        );
        assert_eq!(
            marital_label("separado", None).unwrap(),
            "separado(a) judicialmente"
        );
        assert_eq!(
            marital_label("uniao_estavel", None).unwrap(),
            "em união estável"
        );
        assert_eq!(marital_label("viuvo", None).unwrap(), "viúvo(a)");
        assert!(marital_label("noivo", Some("M")).is_none());
    }

    #[test]
    fn phones() {
        assert_eq!(format_phone("5511987654321"), "(11) 98765-4321");
        assert_eq!(format_phone("1133334444"), "(11) 3333-4444");
    }
}

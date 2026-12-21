//! Cliente da API pública do DJEN (Diário de Justiça Eletrônico Nacional — CNJ).
//!
//! Única parte do LawCRM que acessa a internet. A busca usa só o número da OAB, a UF e o
//! intervalo de datas, e devolve publicações de todos os tribunais do país. Nada pessoal do
//! escritório é enviado além da OAB/UF consultada; o User-Agent é genérico.
//! O log registra apenas contagens e códigos HTTP — nunca o texto das publicações.

use std::time::Duration;

use serde_json::Value;

use crate::error::{AppError, AppResult};

pub const BASE: &str = "https://comunicaapi.pje.jus.br/api/v1/comunicacao";
/// Página máxima aceita pela API.
pub const PAGE_SIZE: usize = 100;
/// Teto de páginas por advogado e busca (10.000 publicações): protege contra laços infinitos.
pub const MAX_PAGES: usize = 100;
const USER_AGENT: &str = concat!("LawCRM/", env!("CARGO_PKG_VERSION"));

/// Uma publicação (comunicação processual) já normalizada.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Item {
    pub djen_id: i64,
    pub hash: Option<String>,
    /// AAAA-MM-DD
    pub date: String,
    pub court: Option<String>,
    pub organ: Option<String>,
    pub kind: Option<String>,
    pub doc_type: Option<String>,
    pub class_name: Option<String>,
    /// Só dígitos.
    pub case_number: Option<String>,
    /// Texto puro (sem HTML).
    pub text: String,
    pub link: Option<String>,
    pub parties: Vec<String>,
    /// (nome, número da OAB, UF)
    pub lawyers: Vec<(String, String, String)>,
}

/// Certidão de publicação no DJEN (PDF), a partir do hash da comunicação.
pub fn certidao_url(hash: &str) -> String {
    let safe: String = hash.chars().filter(char::is_ascii_alphanumeric).collect();
    format!("{BASE}/{safe}/certidao")
}

/// "123.456" → "123456"; "SP 12345" → "12345". A API espera só o número.
pub fn oab_number(oab: &str) -> String {
    oab.chars().filter(char::is_ascii_digit).collect()
}

fn s(v: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|k| match v.get(*k) {
        Some(Value::String(x)) if !x.trim().is_empty() => Some(x.trim().to_string()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    })
}

/// "2026-12-18", "2026-12-18T00:00:00" ou "18/12/2026" → "2026-12-18".
pub fn iso_date(raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.len() >= 10 && t.as_bytes()[4] == b'-' {
        let d = &t[..10];
        return chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d")
            .ok()
            .map(|_| d.to_string());
    }
    chrono::NaiveDate::parse_from_str(t.get(..10)?, "%d/%m/%Y")
        .ok()
        .map(|d| d.format("%Y-%m-%d").to_string())
}

/// HTML simples → texto: quebras em `<br>`/`</p>`, sem tags, entidades comuns decodificadas,
/// espaços em excesso removidos.
pub fn plain_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut chars = html.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if c == '<' {
            let rest = &html[i..];
            let end = rest.find('>').map(|e| i + e);
            let tag = rest
                .get(1..rest.find('>').unwrap_or(rest.len()))
                .unwrap_or("")
                .trim_start_matches('/')
                .split(|ch: char| ch.is_whitespace() || ch == '/')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if matches!(
                tag.as_str(),
                "br" | "p" | "div" | "tr" | "li" | "h1" | "h2" | "h3"
            ) {
                out.push('\n');
            }
            match end {
                Some(e) => {
                    while chars.peek().is_some_and(|(j, _)| *j <= e) {
                        chars.next();
                    }
                }
                None => break,
            }
        } else {
            out.push(c);
        }
    }
    let decoded = decode_entities(&out);
    let lines: Vec<String> = decoded
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    // no máximo uma linha em branco seguida
    let mut text = String::new();
    let mut blank = 0;
    for l in lines {
        if l.is_empty() {
            blank += 1;
            if blank > 1 || text.is_empty() {
                continue;
            }
        } else {
            blank = 0;
        }
        text.push_str(&l);
        text.push('\n');
    }
    text.trim().to_string()
}

/// Entidades HTML mais comuns em textos jurídicos (acentos, símbolos) e as numéricas.
fn decode_entities(src: &str) -> String {
    const NAMED: &[(&str, &str)] = &[
        ("nbsp", " "),
        ("quot", "\""),
        ("apos", "'"),
        ("lt", "<"),
        ("gt", ">"),
        ("amp", "&"),
        ("ordm", "º"),
        ("ordf", "ª"),
        ("sect", "§"),
        ("deg", "°"),
        ("ndash", "–"),
        ("mdash", "—"),
        ("ldquo", "“"),
        ("rdquo", "”"),
        ("lsquo", "‘"),
        ("rsquo", "’"),
        ("hellip", "…"),
        ("aacute", "á"),
        ("eacute", "é"),
        ("iacute", "í"),
        ("oacute", "ó"),
        ("uacute", "ú"),
        ("Aacute", "Á"),
        ("Eacute", "É"),
        ("Iacute", "Í"),
        ("Oacute", "Ó"),
        ("Uacute", "Ú"),
        ("acirc", "â"),
        ("ecirc", "ê"),
        ("ocirc", "ô"),
        ("Acirc", "Â"),
        ("Ecirc", "Ê"),
        ("Ocirc", "Ô"),
        ("atilde", "ã"),
        ("otilde", "õ"),
        ("Atilde", "Ã"),
        ("Otilde", "Õ"),
        ("agrave", "à"),
        ("Agrave", "À"),
        ("ccedil", "ç"),
        ("Ccedil", "Ç"),
        ("uuml", "ü"),
    ];
    let mut out = String::with_capacity(src.len());
    let mut rest = src;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let semi = tail[1..].find(';').filter(|p| *p <= 10).map(|p| p + 1);
        let decoded = semi.and_then(|p| {
            let name = &tail[1..p];
            if let Some(num) = name.strip_prefix('#') {
                let code = match num.strip_prefix(['x', 'X']) {
                    Some(h) => u32::from_str_radix(h, 16).ok(),
                    None => num.parse().ok(),
                };
                code.and_then(char::from_u32).map(|c| (c.to_string(), p))
            } else {
                NAMED
                    .iter()
                    .find(|(n, _)| *n == name)
                    .map(|(_, v)| (v.to_string(), p))
            }
        });
        match decoded {
            Some((text, p)) => {
                out.push_str(&text);
                rest = &tail[p + 1..];
            }
            None => {
                out.push('&');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

pub fn parse_item(v: &Value) -> Option<Item> {
    let djen_id = v.get("id").and_then(|x| {
        x.as_i64()
            .or_else(|| x.as_str().and_then(|s| s.parse().ok()))
    })?;
    let date =
        s(v, &["data_disponibilizacao", "datadisponibilizacao"]).and_then(|d| iso_date(&d))?;
    let case_number = s(v, &["numero_processo", "numeroprocessocommascara"])
        .map(|n| n.chars().filter(char::is_ascii_digit).collect::<String>())
        .filter(|n| !n.is_empty());
    let parties = v
        .get("destinatarios")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(|d| s(d, &["nome"])).collect())
        .unwrap_or_default();
    let lawyers = v
        .get("destinatarioadvogados")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|d| {
                    let adv = d.get("advogado").unwrap_or(d);
                    Some((
                        s(adv, &["nome"])?,
                        s(adv, &["numero_oab", "numeroOab"]).unwrap_or_default(),
                        s(adv, &["uf_oab", "ufOab"]).unwrap_or_default(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    Some(Item {
        djen_id,
        hash: s(v, &["hash"]),
        date,
        court: s(v, &["siglaTribunal", "sigla_tribunal"]),
        organ: s(v, &["nomeOrgao", "nome_orgao"]),
        kind: s(v, &["tipoComunicacao", "tipo_comunicacao"]),
        doc_type: s(v, &["tipoDocumento", "tipo_documento"]),
        class_name: s(v, &["nomeClasse", "nome_classe"]),
        case_number,
        text: s(v, &["texto"]).map(|t| plain_text(&t)).unwrap_or_default(),
        link: s(v, &["link"]).filter(|l| l.starts_with("http")),
        parties,
        lawyers,
    })
}

/// Página da API: itens válidos e o total informado (se houver).
pub fn parse_page(body: &Value) -> AppResult<(Vec<Item>, usize, Option<usize>)> {
    let items = body
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::validation("Resposta inesperada do DJEN."))?;
    let parsed: Vec<Item> = items.iter().filter_map(parse_item).collect();
    let count = body
        .get("count")
        .and_then(Value::as_u64)
        .map(|c| c as usize);
    Ok((parsed, items.len(), count))
}

pub fn client() -> AppResult<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| AppError::Internal(format!("cliente HTTP: {e}")))
}

fn offline(e: &reqwest::Error) -> AppError {
    tracing::warn!(error = %e, "DJEN: falha de conexão");
    if e.is_timeout() {
        AppError::validation("O DJEN demorou demais para responder. Tente de novo em instantes.")
    } else {
        AppError::validation(
            "Não foi possível conectar ao DJEN (CNJ). Confira a internet e tente de novo.",
        )
    }
}

/// Busca todas as publicações de uma OAB/UF no intervalo (datas AAAA-MM-DD, inclusive).
pub async fn fetch(
    client: &reqwest::Client,
    oab: &str,
    uf: &str,
    from: &str,
    to: &str,
) -> AppResult<Vec<Item>> {
    let number = oab_number(oab);
    if number.is_empty() || uf.len() != 2 {
        return Err(AppError::validation("OAB ou UF inválida."));
    }
    let mut all = Vec::new();
    for page in 1..=MAX_PAGES {
        let query = [
            ("numeroOab", number.clone()),
            ("ufOab", uf.to_uppercase()),
            ("dataDisponibilizacaoInicio", from.to_string()),
            ("dataDisponibilizacaoFim", to.to_string()),
            ("pagina", page.to_string()),
            ("itensPorPagina", PAGE_SIZE.to_string()),
        ];
        let mut attempt = 0;
        let resp = loop {
            let r = client
                .get(BASE)
                .query(&query)
                .send()
                .await
                .map_err(|e| offline(&e))?;
            // limite de requisições: espera e tenta de novo algumas vezes
            if r.status().as_u16() == 429 && attempt < 3 {
                attempt += 1;
                tracing::info!(attempt, "DJEN: limite de requisições, aguardando");
                tokio::time::sleep(Duration::from_secs(5 * attempt)).await;
                continue;
            }
            break r;
        };
        let status = resp.status();
        if !status.is_success() {
            tracing::warn!(status = status.as_u16(), "DJEN: resposta de erro");
            return Err(AppError::validation(match status.as_u16() {
                429 => {
                    "O DJEN limitou as consultas. Aguarde um minuto e tente de novo.".to_string()
                }
                400 | 422 => {
                    "O DJEN recusou a consulta. Confira o intervalo de datas e a OAB.".to_string()
                }
                c => format!("O DJEN está indisponível no momento (erro {c}). Tente mais tarde."),
            }));
        }
        let body: Value = resp.json().await.map_err(|e| {
            tracing::warn!(error = %e, "DJEN: resposta não é JSON");
            AppError::validation("Resposta inesperada do DJEN.")
        })?;
        let (items, raw_len, count) = parse_page(&body)?;
        all.extend(items);
        let done = raw_len < PAGE_SIZE || count.is_some_and(|c| page * PAGE_SIZE >= c);
        if done {
            break;
        }
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn oab_and_dates() {
        assert_eq!(oab_number("123.456"), "123456");
        assert_eq!(oab_number("SP 12345"), "12345");
        assert_eq!(iso_date("2026-12-18").as_deref(), Some("2026-12-18"));
        assert_eq!(
            iso_date("2026-12-18T03:00:00").as_deref(),
            Some("2026-12-18")
        );
        assert_eq!(iso_date("18/12/2026").as_deref(), Some("2026-12-18"));
        assert_eq!(iso_date("31/02/2026"), None);
        assert_eq!(iso_date("x"), None);
    }

    #[test]
    fn html_becomes_plain_text() {
        let t = plain_text(
            "<p>Intima&ccedil;&atilde;o</p><p>Fica  a parte <b>intimada</b> &amp; ciente.<br/>Prazo: 15 dias.</p><p></p><p></p><p>Art. 5&ordm;</p>",
        );
        assert_eq!(
            t,
            "Intimação\n\nFica a parte intimada & ciente.\nPrazo: 15 dias.\n\nArt. 5º"
        );
        assert_eq!(
            decode_entities("R&#36; 10 &#x41; &foo; & x"),
            "R$ 10 A &foo; & x"
        );
        assert_eq!(plain_text("sem tags"), "sem tags");
        assert_eq!(plain_text("a < b"), "a");
    }

    #[test]
    fn parses_an_api_page() {
        let body = json!({
            "status": "success",
            "count": 2,
            "items": [
                {
                    "id": 412345678,
                    "data_disponibilizacao": "2026-12-18",
                    "siglaTribunal": "TJSP",
                    "tipoComunicacao": "Intimação",
                    "nomeOrgao": "1ª Vara Cível de Campinas",
                    "texto": "<p>Fica intimado o advogado.</p>",
                    "numero_processo": "00012345620268260100",
                    "numeroprocessocommascara": "0001234-56.2026.8.26.0100",
                    "link": "https://esaj.tjsp.jus.br/doc/1",
                    "tipoDocumento": "Despacho",
                    "nomeClasse": "Procedimento Comum Cível",
                    "hash": "abc123",
                    "destinatarios": [{"nome": "ANA COSTA", "polo": "A"}],
                    "destinatarioadvogados": [
                        {"advogado": {"nome": "CAMILA PIRES", "numero_oab": "198443", "uf_oab": "RJ"}}
                    ]
                },
                {"id": "7", "datadisponibilizacao": "17/12/2026", "texto": "Edital", "link": "javascript:x"},
                {"sem": "id"}
            ]
        });
        let (items, raw, count) = parse_page(&body).unwrap();
        assert_eq!((raw, count), (3, Some(2)));
        assert_eq!(items.len(), 2);
        let a = &items[0];
        assert_eq!(a.djen_id, 412345678);
        assert_eq!(a.date, "2026-12-18");
        assert_eq!(a.court.as_deref(), Some("TJSP"));
        assert_eq!(a.case_number.as_deref(), Some("00012345620268260100"));
        assert_eq!(a.text, "Fica intimado o advogado.");
        assert_eq!(a.parties, vec!["ANA COSTA"]);
        assert_eq!(
            a.lawyers,
            vec![("CAMILA PIRES".into(), "198443".into(), "RJ".into())]
        );
        assert_eq!(items[1].djen_id, 7);
        assert_eq!(items[1].date, "2026-12-17");
        assert_eq!(items[1].link, None, "só links http(s)");
        assert!(parse_page(&json!({"erro": 1})).is_err());
    }
}

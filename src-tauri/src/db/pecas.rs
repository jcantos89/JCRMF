//! Ferramentas do cliente: procuração (com histórico dos poderes) e declaração de hipossuficiência.

use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use crate::db::{clients, lawyers};
use crate::domain::pecas::{self, Grantee, Grantor};
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Clone, PartialEq, Eq)]
pub struct PowerOfAttorney {
    pub id: i64,
    pub client_id: i64,
    pub lawyer_ids: Vec<i64>,
    pub lawyer_names: Vec<String>,
    pub powers: Vec<String>,
    pub special: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct PowerOfAttorneyInput {
    pub lawyer_ids: Vec<i64>,
    pub powers: Vec<String>,
    pub special: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct DocumentText {
    pub text: String,
    /// O que faltou no cadastro (o texto sai mesmo assim, com o campo omitido).
    pub missing: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct PowersInfo {
    /// Procuração mais recente gerada para o cliente.
    pub last: Option<PowerOfAttorney>,
    /// Advogados responsáveis pelos processos ativos do cliente (sugestão de outorgados).
    pub suggested_lawyer_ids: Vec<i64>,
    /// Poderes disponíveis, na ordem do texto: (chave, rótulo).
    pub catalog: Vec<(&'static str, &'static str)>,
}

fn map(r: &Row<'_>) -> rusqlite::Result<PowerOfAttorney> {
    let json = |i: usize| -> rusqlite::Result<String> { r.get(i) };
    Ok(PowerOfAttorney {
        id: r.get(0)?,
        client_id: r.get(1)?,
        lawyer_ids: serde_json::from_str(&json(2)?).unwrap_or_default(),
        lawyer_names: serde_json::from_str(&json(3)?).unwrap_or_default(),
        powers: serde_json::from_str(&json(4)?).unwrap_or_default(),
        special: r.get(5)?,
        created_at: r.get(6)?,
    })
}

pub fn info(conn: &Connection, client_id: i64) -> AppResult<PowersInfo> {
    clients::get(conn, client_id)?;
    let last = conn
        .query_row(
            "SELECT id, client_id, lawyer_ids, lawyer_names, powers, special, created_at
             FROM powers_of_attorney WHERE client_id = ?1 ORDER BY created_at DESC, id DESC LIMIT 1",
            [client_id],
            map,
        )
        .optional()?;
    let mut stmt = conn.prepare(
        "SELECT c.lawyer_id FROM cases c JOIN lawyers l ON l.id = c.lawyer_id
         WHERE c.client_id = ?1 AND c.status IN ('Ativo', 'Suspenso') AND l.active = 1
         GROUP BY c.lawyer_id ORDER BY MAX(COALESCE(c.opened_at, '')) DESC",
    )?;
    let suggested_lawyer_ids = stmt
        .query_map([client_id], |r| r.get(0))?
        .collect::<Result<Vec<i64>, _>>()?;
    Ok(PowersInfo {
        last,
        suggested_lawyer_ids,
        catalog: pecas::POWERS.iter().map(|(k, l, _)| (*k, *l)).collect(),
    })
}

/// "Nome — cargo" do administrador da PJ (assinatura das peças).
fn signer(c: &clients::Client) -> Option<String> {
    let name = c
        .rep_name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())?;
    let role = c
        .rep_role
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| match c.rep_sex.as_deref() {
            Some("F") => "administradora".into(),
            Some("M") => "administrador".into(),
            _ => "administrador(a)".into(),
        });
    Some(format!("{name} — {role}"))
}

fn grantor_parts(
    conn: &Connection,
    client_id: i64,
    today: NaiveDate,
) -> AppResult<(clients::Client, String, Vec<String>, String)> {
    let c = clients::get(conn, client_id)?;
    let q = clients::qualification(conn, client_id)?;
    let mut missing: Vec<String> = q.missing.iter().map(|m| m.to_string()).collect();
    if c.city.as_deref().map(str::trim).unwrap_or("").is_empty() {
        missing.push("cidade (local da assinatura)".into());
    }
    let place = pecas::place_and_date(c.city.as_deref(), c.state.as_deref(), today);
    Ok((c, q.text, missing, place))
}

/// Gera o texto da procuração e grava os poderes marcados no histórico do cliente.
pub fn power_of_attorney(
    conn: &Connection,
    client_id: i64,
    input: PowerOfAttorneyInput,
    today: NaiveDate,
) -> AppResult<(DocumentText, PowerOfAttorney)> {
    let mut ids = input.lawyer_ids.clone();
    ids.dedup();
    if ids.is_empty() {
        return Err(AppError::validation(
            "Escolha ao menos um advogado (outorgado).",
        ));
    }
    let mut powers: Vec<String> = Vec::new();
    for p in &input.powers {
        if !pecas::is_power(p) {
            return Err(AppError::validation("Poder desconhecido na procuração."));
        }
        if !powers.contains(p) {
            powers.push(p.clone());
        }
    }
    // grava na ordem da lista (estável para comparar e exibir)
    powers.sort_by_key(|p| pecas::POWERS.iter().position(|(k, _, _)| k == p));
    let special = input
        .special
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    if special.as_ref().is_some_and(|s| s.chars().count() > 1000) {
        return Err(AppError::validation(
            "Poderes específicos: no máximo 1.000 caracteres.",
        ));
    }
    if powers.is_empty() && special.is_none() {
        return Err(AppError::validation("Marque ao menos um poder."));
    }

    let (c, client_q, mut missing, place) = grantor_parts(conn, client_id, today)?;
    let signer = signer(&c);
    let mut grantees = Vec::new();
    for id in &ids {
        let l = lawyers::get(conn, *id)
            .map_err(|_| AppError::validation("Advogado não encontrado."))?;
        let q = lawyers::qualification(conn, *id)?;
        for m in &q.missing {
            missing.push(format!("{} de {}", m, l.name));
        }
        grantees.push((l, q.text));
    }
    let text = pecas::power_of_attorney(
        &Grantor {
            name: &c.name,
            kind: &c.kind,
            sex: c.sex.as_deref(),
            qualification: &client_q,
            signer: signer.as_deref(),
        },
        &grantees
            .iter()
            .map(|(l, q)| Grantee {
                sex: l.sex.as_deref(),
                qualification: q,
            })
            .collect::<Vec<_>>(),
        &powers,
        special.as_deref(),
        &place,
    );

    let names: Vec<&str> = grantees.iter().map(|(l, _)| l.name.as_str()).collect();
    conn.execute(
        "INSERT INTO powers_of_attorney (client_id, lawyer_ids, lawyer_names, powers, special)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            client_id,
            serde_json::to_string(&ids).unwrap_or_else(|_| "[]".into()),
            serde_json::to_string(&names).unwrap_or_else(|_| "[]".into()),
            serde_json::to_string(&powers).unwrap_or_else(|_| "[]".into()),
            special
        ],
    )?;
    let saved = conn.query_row(
        "SELECT id, client_id, lawyer_ids, lawyer_names, powers, special, created_at
         FROM powers_of_attorney WHERE id = ?1",
        [conn.last_insert_rowid()],
        map,
    )?;
    Ok((DocumentText { text, missing }, saved))
}

pub fn hardship(conn: &Connection, client_id: i64, today: NaiveDate) -> AppResult<DocumentText> {
    let (c, q, missing, place) = grantor_parts(conn, client_id, today)?;
    let signer = signer(&c);
    let text = pecas::hardship_declaration(
        &Grantor {
            name: &c.name,
            kind: &c.kind,
            sex: c.sex.as_deref(),
            qualification: &q,
            signer: signer.as_deref(),
        },
        &place,
    );
    Ok(DocumentText { text, missing })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 21).unwrap()
    }

    #[test]
    fn generates_and_remembers_powers() {
        let db = Db::open_in_memory().unwrap();
        let mut conn = db.conn().unwrap();
        crate::db::seed::seed_demo_at(&mut conn, today()).unwrap();
        let client = 1;
        let info0 = info(&conn, client).unwrap();
        assert!(info0.last.is_none());
        assert!(!info0.suggested_lawyer_ids.is_empty());

        let input = PowerOfAttorneyInput {
            lawyer_ids: vec![info0.suggested_lawyer_ids[0]],
            powers: vec![
                "transigir".into(),
                "foro".into(),
                "transigir".into(),
                "extra".into(),
            ],
            special: Some("  representação perante o INSS ".into()),
        };
        let (doc, saved) = power_of_attorney(&conn, client, input.clone(), today()).unwrap();
        assert!(doc.text.starts_with("PROCURAÇÃO\n\nOUTORGANTE: "));
        assert!(doc.text.contains(", 21 de dezembro de 2026."));
        assert!(doc
            .text
            .contains("Poderes específicos: representação perante o INSS."));
        assert_eq!(saved.powers, vec!["foro", "extra", "transigir"]);
        assert_eq!(
            saved.special.as_deref(),
            Some("representação perante o INSS")
        );
        assert_eq!(saved.lawyer_names.len(), 1);
        assert_eq!(info(&conn, client).unwrap().last, Some(saved));

        let bad = |i: PowerOfAttorneyInput| power_of_attorney(&conn, client, i, today()).is_err();
        assert!(bad(PowerOfAttorneyInput {
            lawyer_ids: vec![],
            ..input.clone()
        }));
        assert!(bad(PowerOfAttorneyInput {
            lawyer_ids: vec![999],
            ..input.clone()
        }));
        assert!(bad(PowerOfAttorneyInput {
            powers: vec!["vender".into()],
            ..input.clone()
        }));
        assert!(bad(PowerOfAttorneyInput {
            powers: vec![],
            special: None,
            ..input.clone()
        }));
        assert!(bad(PowerOfAttorneyInput {
            special: Some("x".repeat(1001)),
            ..input.clone()
        }));
        assert!(matches!(info(&conn, 9999), Err(AppError::NotFound)));

        let h = hardship(&conn, client, today()).unwrap();
        assert!(h
            .text
            .starts_with("DECLARAÇÃO DE HIPOSSUFICIÊNCIA ECONÔMICA"));
        assert!(h.text.contains(", 21 de dezembro de 2026."));
    }

    #[test]
    fn reports_missing_city() {
        let db = Db::open_in_memory().unwrap();
        let conn = db.conn().unwrap();
        conn.execute(
            "INSERT INTO clients (kind, name) VALUES ('PF', 'Fulano')",
            [],
        )
        .unwrap();
        let h = hardship(&conn, 1, today()).unwrap();
        assert!(h.missing.iter().any(|m| m.starts_with("cidade")));
        assert!(h.text.contains("____, 21 de dezembro de 2026."));
    }
}

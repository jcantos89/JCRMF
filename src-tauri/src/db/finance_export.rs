//! Exportação das finanças para o contador.
//!
//! * XML (`lawcrm-financeiro`, versão 1): todos os lançamentos do período, com cliente e
//!   CPF/CNPJ, processo, contrato/parcela, NFS-e e um resumo. Não existe um leiaute oficial da
//!   Receita Federal para livro-caixa em XML; este é um formato aberto e autodescrito, fácil de
//!   importar em planilhas e sistemas contábeis. Valores em reais com ponto decimal (`1234.56`),
//!   datas `AAAA-MM-DD`, texto em UTF-8.
//!
//! * CSV do Carnê-Leão Web (leiaute oficial de "Importar Escrituração" da Receita Federal,
//!   manual do Carnê-Leão > Tabelas auxiliares > Formato do arquivo): campos separados por `;`,
//!   sem aspas, datas DD/MM/AAAA, valores `1234,56` sem separador de milhar, documentos só com
//!   dígitos, no máximo 1.000 linhas por arquivo, todas do mesmo ano, ISO-8859-1 com CRLF (como
//!   os modelos oficiais). Rendimentos (13 campos): honorários recebidos como trabalho não
//!   assalariado (`R01.001.001`), ocupação 241 (Advogado), de PF (CPF) ou PJ (CNPJ, sem IRRF).
//!   Pagamentos (4 campos, plano de contas padrão): só as despesas cuja conta é inequívoca.
//!
//! Nada aqui grava em log: os dados exportados contêm nomes e documentos de clientes.

use rusqlite::{params, Connection};

use crate::db::{lawyers, settings};
use crate::domain::{cnj, documents, legal};
use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportRow {
    pub id: i64,
    pub date: String,
    pub direction: String,
    pub status: String,
    pub amount_cents: i64,
    pub category: String,
    pub description: Option<String>,
    pub account: String,
    pub payment_method: Option<String>,
    pub nfse_number: Option<String>,
    pub client_kind: Option<String>,
    pub client_name: Option<String>,
    pub client_doc: Option<String>,
    pub case_number: Option<String>,
    pub contract_id: Option<i64>,
    pub installment_no: Option<i64>,
    pub installments: Option<i64>,
}

/// Período validado (datas ISO, início ≤ fim).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Period {
    pub from: String,
    pub to: String,
}

impl Period {
    pub fn new(from: &str, to: &str) -> AppResult<Self> {
        let f = legal::parse_iso_date(from)
            .ok_or_else(|| AppError::validation("Data inicial inválida."))?;
        let t = legal::parse_iso_date(to)
            .ok_or_else(|| AppError::validation("Data final inválida."))?;
        if f > t {
            return Err(AppError::validation(
                "A data inicial é depois da data final.",
            ));
        }
        Ok(Self {
            from: f.format("%Y-%m-%d").to_string(),
            to: t.format("%Y-%m-%d").to_string(),
        })
    }
}

pub fn rows(conn: &Connection, p: &Period) -> AppResult<Vec<ExportRow>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.date, t.direction, t.status, t.amount_cents, t.category, t.description, a.name,
                t.payment_method, t.nfse_number, c.kind, c.name, c.cpf_cnpj, k.number,
                t.contract_id, t.installment_no, ct.installments
         FROM transactions t
         JOIN accounts a ON a.id = t.account_id
         LEFT JOIN clients c ON c.id = t.client_id
         LEFT JOIN cases k ON k.id = t.case_id
         LEFT JOIN contracts ct ON ct.id = t.contract_id
         WHERE t.date BETWEEN ?1 AND ?2
         ORDER BY t.date, t.id",
    )?;
    let out = stmt
        .query_map(params![p.from, p.to], |r| {
            Ok(ExportRow {
                id: r.get(0)?,
                date: r.get(1)?,
                direction: r.get(2)?,
                status: r.get(3)?,
                amount_cents: r.get(4)?,
                category: r.get(5)?,
                description: r.get(6)?,
                account: r.get(7)?,
                payment_method: r.get(8)?,
                nfse_number: r.get(9)?,
                client_kind: r.get(10)?,
                client_name: r.get(11)?,
                client_doc: r.get::<_, Option<String>>(12)?.filter(|d| !d.is_empty()),
                case_number: r.get::<_, Option<String>>(13)?.filter(|d| !d.is_empty()),
                contract_id: r.get(14)?,
                installment_no: r.get(15)?,
                installments: r.get(16)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(out)
}

/// Escapa texto para conteúdo e atributos XML. Remove caracteres de controle proibidos no XML 1.0.
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            '\t' | '\n' | '\r' => o.push(ch),
            c if (c as u32) < 0x20 => {}
            c => o.push(c),
        }
    }
    o
}

/// Centavos → "1234.56" (ponto decimal, sem milhar).
pub fn decimal(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let a = cents.unsigned_abs();
    format!("{sign}{}.{:02}", a / 100, a % 100)
}

struct Xml {
    out: String,
    depth: usize,
}

impl Xml {
    fn line(&mut self, s: &str) {
        for _ in 0..self.depth {
            self.out.push_str("  ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }
    fn open(&mut self, tag: &str) {
        self.line(&format!("<{tag}>"));
        self.depth += 1;
    }
    fn close(&mut self, name: &str) {
        self.depth -= 1;
        self.line(&format!("</{name}>"));
    }
    fn el(&mut self, name: &str, v: &str) {
        self.line(&format!("<{name}>{}</{name}>", esc(v)));
    }
    fn opt(&mut self, name: &str, v: Option<&str>) {
        if let Some(v) = v.map(str::trim).filter(|v| !v.is_empty()) {
            self.el(name, v);
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ExportTotals {
    pub income: i64,
    pub expense: i64,
    pub income_pending: i64,
    pub expense_pending: i64,
}

pub fn totals(rows: &[ExportRow]) -> ExportTotals {
    let mut t = ExportTotals::default();
    for r in rows {
        let settled = r.status != "Previsto";
        match (r.direction.as_str(), settled) {
            ("in", true) => t.income += r.amount_cents,
            ("in", false) => t.income_pending += r.amount_cents,
            (_, true) => t.expense += r.amount_cents,
            (_, false) => t.expense_pending += r.amount_cents,
        }
    }
    t
}

pub struct Office {
    pub name: Option<String>,
    pub lawyers: Vec<lawyers::Lawyer>,
}

pub fn office(conn: &Connection) -> AppResult<Office> {
    Ok(Office {
        name: settings::get(conn, "firm_name")?.filter(|n| !n.trim().is_empty()),
        lawyers: lawyers::list(conn, true)?,
    })
}

pub fn to_xml(office: &Office, p: &Period, rows: &[ExportRow], generated_at: &str) -> String {
    let mut x = Xml {
        out: String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"),
        depth: 0,
    };
    x.line("<!-- Livro-caixa exportado pelo LawCRM. Valores em reais (ponto decimal); datas AAAA-MM-DD. -->");
    x.line(&format!(
        "<lawcrm-financeiro versao=\"1\" gerado-em=\"{}\">",
        esc(generated_at)
    ));
    x.depth += 1;

    x.open("escritorio");
    x.opt("nome", office.name.as_deref());
    if !office.lawyers.is_empty() {
        x.open("advogados");
        for l in &office.lawyers {
            x.open("advogado");
            x.el("nome", &l.name);
            x.opt("oab", l.oab.as_deref());
            x.opt("oab-uf", l.oab_uf.as_deref());
            x.opt("email", l.email.as_deref());
            x.close("advogado");
        }
        x.close("advogados");
    }
    x.close("escritorio");

    x.line(&format!(
        "<periodo inicio=\"{}\" fim=\"{}\"/>",
        esc(&p.from),
        esc(&p.to)
    ));

    let t = totals(rows);
    x.open("resumo");
    x.el("receitas-recebidas", &decimal(t.income));
    x.el("despesas-pagas", &decimal(t.expense));
    x.el("resultado", &decimal(t.income - t.expense));
    x.el("receitas-a-receber", &decimal(t.income_pending));
    x.el("despesas-a-pagar", &decimal(t.expense_pending));
    x.close("resumo");

    x.line(&format!("<lancamentos quantidade=\"{}\">", rows.len()));
    x.depth += 1;
    for r in rows {
        x.line(&format!(
            "<lancamento id=\"{}\" tipo=\"{}\" situacao=\"{}\">",
            r.id,
            if r.direction == "in" {
                "receita"
            } else {
                "despesa"
            },
            esc(&r.status)
        ));
        x.depth += 1;
        x.el("data", &r.date);
        x.el("valor", &decimal(r.amount_cents));
        x.el("categoria", &r.category);
        x.opt("descricao", r.description.as_deref());
        x.el("conta", &r.account);
        x.opt("forma-pagamento", r.payment_method.as_deref());
        x.opt("nfse", r.nfse_number.as_deref());
        if let Some(name) = &r.client_name {
            x.line(&format!(
                "<cliente tipo=\"{}\">",
                esc(r.client_kind.as_deref().unwrap_or("PF"))
            ));
            x.depth += 1;
            x.el("nome", name);
            x.opt("cpf-cnpj", r.client_doc.as_deref());
            x.close("cliente");
        }
        if let Some(n) = &r.case_number {
            x.el("processo", &cnj::format(n));
        }
        if let Some(cid) = r.contract_id {
            let mut a = format!("<contrato id=\"{cid}\"");
            if let (Some(i), Some(n)) = (r.installment_no, r.installments) {
                a.push_str(&format!(" parcela=\"{i}\" parcelas=\"{n}\""));
            }
            a.push_str("/>");
            x.line(&a);
        }
        x.close("lancamento");
    }
    x.close("lancamentos");
    x.close("lawcrm-financeiro");
    x.out
}

// ================================================================ Carnê-Leão Web

/// Rendimento do trabalho não assalariado.
pub const CL_INCOME_CODE: &str = "R01.001.001";
/// Código de ocupação "Advogado" na tabela do Carnê-Leão.
pub const CL_LAWYER_OCCUPATION: &str = "241";
/// Limite de linhas por arquivo de importação.
pub const CL_MAX_LINES: usize = 1000;
/// Receitas que não são rendimento do advogado (o cliente só devolve o que foi adiantado).
pub const CL_NOT_INCOME: &[&str] = &["Reembolso de custas"];
/// Despesas dedutíveis do livro-caixa com conta certa no plano de contas padrão.
pub const CL_EXPENSE_CODES: &[(&str, &str)] = &[
    ("Aluguel", "P10.01.00002"),
    ("Material de escritório", "P10.01.00012"),
    ("Salários", "P10.01.00013"),
];

#[derive(Debug, Default, PartialEq, Eq)]
pub struct CarneLeao {
    pub income: Vec<String>,
    pub payments: Vec<String>,
    /// Recebimentos que ficaram de fora por falta de CPF/CNPJ válido do cliente.
    pub skipped_no_doc: usize,
    /// Despesas pagas sem conta definida no plano padrão (ficam para o contador).
    pub skipped_expenses: usize,
}

/// "1234,56"
fn cl_value(cents: i64) -> String {
    format!("{},{:02}", cents / 100, cents % 100)
}

/// "2026-03-15" → "15/03/2026"
fn cl_date(iso: &str) -> String {
    match legal::parse_iso_date(iso) {
        Some(d) => d.format("%d/%m/%Y").to_string(),
        None => String::new(),
    }
}

/// Histórico: até 255 caracteres, sem `;`, aspas ou quebras de linha (quebram a importação).
pub fn cl_text(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| match c {
            ';' => ',',
            '"' | '\'' | '“' | '”' | '‘' | '’' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(255)
        .collect()
}

fn history(r: &ExportRow) -> String {
    let mut h = match r
        .description
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty())
    {
        Some(d) if d.starts_with(&r.category) => d.to_string(),
        Some(d) => format!("{} - {d}", r.category),
        None => r.category.clone(),
    };
    if let Some(n) = &r.nfse_number {
        h.push_str(&format!(" - NFS-e {n}"));
    }
    cl_text(&h)
}

pub fn carne_leao(rows: &[ExportRow]) -> CarneLeao {
    let mut out = CarneLeao::default();
    for r in rows {
        if r.status == "Previsto" {
            continue; // o Carnê-Leão é regime de caixa: só o que foi recebido/pago
        }
        if r.direction == "in" {
            if CL_NOT_INCOME.contains(&r.category.as_str()) {
                continue;
            }
            let doc = r
                .client_doc
                .as_deref()
                .map(documents::normalize)
                .unwrap_or_default();
            let head = format!(
                "{};{CL_INCOME_CODE};{CL_LAWYER_OCCUPATION};{};;{}",
                cl_date(&r.date),
                cl_value(r.amount_cents),
                history(r)
            );
            match r.client_kind.as_deref() {
                // Mesma quantidade de campos das linhas dos modelos oficiais:
                // 7 recebido de; 8 CPF titular; 9 CPF beneficiário (o próprio cliente)
                Some("PF") if documents::is_valid_cpf(&doc) => {
                    out.income.push(format!("{head};PF;{doc};{doc}"));
                }
                // 10 CPF não informado (vazio); 11 CNPJ; 12 indicador de IRRF (N: o app não controla retenções)
                Some("PJ") if documents::is_valid_cnpj(&doc) => {
                    out.income.push(format!("{head};PJ;;;;{doc};N"));
                }
                _ => out.skipped_no_doc += 1,
            }
        } else {
            match CL_EXPENSE_CODES.iter().find(|(c, _)| *c == r.category) {
                Some((_, code)) => out.payments.push(format!(
                    "{};{code};{};{}",
                    cl_date(&r.date),
                    cl_value(r.amount_cents),
                    history(r)
                )),
                None => out.skipped_expenses += 1,
            }
        }
    }
    out
}

/// Conteúdo de um arquivo: ISO-8859-1 com CRLF, como os modelos da Receita.
/// Caracteres fora do Latin-1 viram equivalentes simples ("—" → "-") ou "?".
pub fn cl_file(lines: &[String]) -> Vec<u8> {
    let mut out = Vec::new();
    for l in lines {
        for c in l.chars() {
            match c {
                c if (c as u32) <= 0xFF => out.push(c as u32 as u8),
                '—' | '–' | '‐' | '−' => out.push(b'-'),
                '…' => out.extend_from_slice(b"..."),
                _ => out.push(b'?'),
            }
        }
        out.extend_from_slice(b"\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::contracts::{self, ContractInput};
    use crate::db::Db;

    #[test]
    fn escaping_and_decimals() {
        assert_eq!(
            esc("A & B <x> \"q\" 'a'\u{1}"),
            "A &amp; B &lt;x&gt; &quot;q&quot; &apos;a&apos;"
        );
        assert_eq!(decimal(123_456), "1234.56");
        assert_eq!(decimal(5), "0.05");
        assert_eq!(decimal(-150), "-1.50");
        assert!(Period::new("2026-12-31", "2026-01-01").is_err());
        assert!(Period::new("2026-13-01", "2026-12-01").is_err());
    }

    #[test]
    fn xml_has_everything_the_accountant_needs() {
        let db = Db::open_in_memory().unwrap();
        let c = db.conn().unwrap();
        c.execute_batch(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('firm_name', 'Costa & Lima Advogados');
             INSERT INTO lawyers (name, oab, oab_uf, email) VALUES ('Ana Costa', '123456', 'SP', 'ana@x.com');
             INSERT INTO clients (id, kind, name, cpf_cnpj) VALUES (1, 'PF', 'João <Silva>', '52998224725');
             INSERT INTO cases (id, client_id, area, number) VALUES (10, 1, 'Cível', '00012345620268260100');",
        )
        .unwrap();
        let acc: i64 = c
            .query_row("SELECT id FROM accounts LIMIT 1", [], |r| r.get(0))
            .unwrap();
        contracts::create(
            &c,
            ContractInput {
                client_id: 1,
                case_id: Some(10),
                description: "Honorários".into(),
                total_cents: 300_000,
                payment_kind: "parcelado".into(),
                installments: 2,
                signed_at: "2026-11-01".into(),
                due_dates: vec!["2026-11-10".into(), "2027-01-10".into()],
                first_paid: true,
                account_id: acc,
                category: "Honorários".into(),
                payment_method: Some("PIX".into()),
                notes: None,
                ..Default::default()
            },
        )
        .unwrap();
        c.execute(
            "UPDATE transactions SET nfse_number = '2026/77' WHERE installment_no = 1",
            [],
        )
        .unwrap();
        c.execute(
            "INSERT INTO transactions (account_id, direction, amount_cents, category, date, status)
             VALUES (?1, 'out', 12_000, 'Aluguel', '2026-11-05', 'Pago')",
            [acc],
        )
        .unwrap();

        let p = Period::new("2026-01-01", "2026-12-31").unwrap();
        let rows = rows(&c, &p).unwrap();
        assert_eq!(rows.len(), 2, "a parcela de 2027 fica fora do período");
        let xml = to_xml(&office(&c).unwrap(), &p, &rows, "2026-12-21T10:00:00");
        for needle in [
            "<lawcrm-financeiro versao=\"1\" gerado-em=\"2026-12-21T10:00:00\">",
            "<nome>Costa &amp; Lima Advogados</nome>",
            "<oab>123456</oab>",
            "<periodo inicio=\"2026-01-01\" fim=\"2026-12-31\"/>",
            "<receitas-recebidas>1500.00</receitas-recebidas>",
            "<despesas-pagas>120.00</despesas-pagas>",
            "<resultado>1380.00</resultado>",
            "<lancamentos quantidade=\"2\">",
            "tipo=\"receita\" situacao=\"Recebido\"",
            "<nome>João &lt;Silva&gt;</nome>",
            "<cpf-cnpj>52998224725</cpf-cnpj>",
            "<nfse>2026/77</nfse>",
            "<processo>0001234-56.2026.8.26.0100</processo>",
            "parcela=\"1\" parcelas=\"2\"/>",
            "tipo=\"despesa\" situacao=\"Pago\"",
        ] {
            assert!(xml.contains(needle), "faltou {needle}\n{xml}");
        }
        assert!(xml.ends_with("</lawcrm-financeiro>\n"));
        // tags equilibradas
        assert_eq!(
            xml.matches("<lancamento ").count(),
            xml.matches("</lancamento>").count()
        );
    }

    fn row(
        dir: &str,
        status: &str,
        cents: i64,
        cat: &str,
        kind: Option<&str>,
        doc: Option<&str>,
    ) -> ExportRow {
        ExportRow {
            id: 1,
            date: "2026-03-05".into(),
            direction: dir.into(),
            status: status.into(),
            amount_cents: cents,
            category: cat.into(),
            description: Some("Honorários; parcela \"1/3\" — João".into()),
            account: "Banco".into(),
            payment_method: None,
            nfse_number: Some("2026/7".into()),
            client_kind: kind.map(Into::into),
            client_name: Some("João".into()),
            client_doc: doc.map(Into::into),
            case_number: None,
            contract_id: None,
            installment_no: None,
            installments: None,
        }
    }

    #[test]
    fn carne_leao_follows_the_official_layout() {
        let rows = vec![
            row(
                "in",
                "Recebido",
                123_456,
                "Honorários",
                Some("PF"),
                Some("52998224725"),
            ),
            row(
                "in",
                "Recebido",
                50_000,
                "Honorários",
                Some("PJ"),
                Some("11222333000181"),
            ),
            row(
                "in",
                "Previsto",
                99,
                "Honorários",
                Some("PF"),
                Some("52998224725"),
            ),
            row("in", "Recebido", 700, "Honorários", Some("PF"), None),
            row(
                "in",
                "Recebido",
                700,
                "Honorários",
                Some("PF"),
                Some("11111111111"),
            ),
            row(
                "in",
                "Recebido",
                4_500,
                "Reembolso de custas",
                Some("PF"),
                Some("52998224725"),
            ),
            row("out", "Pago", 250_000, "Aluguel", None, None),
            row("out", "Pago", 1_000, "Custas processuais", None, None),
            row("out", "Previsto", 1_000, "Aluguel", None, None),
        ];
        let cl = carne_leao(&rows);
        assert_eq!(
            cl.income,
            vec![
                "05/03/2026;R01.001.001;241;1234,56;;Honorários, parcela 1/3 — João - NFS-e 2026/7;PF;52998224725;52998224725",
                "05/03/2026;R01.001.001;241;500,00;;Honorários, parcela 1/3 — João - NFS-e 2026/7;PJ;;;;11222333000181;N",
            ]
        );
        // como nas linhas dos modelos oficiais: 9 campos (PF) e 12 (PJ sem IRRF)
        assert_eq!(cl.income[0].split(';').count(), 9);
        assert_eq!(cl.income[1].split(';').count(), 12);
        assert_eq!(
            cl.payments,
            vec!["05/03/2026;P10.01.00002;2500,00;Aluguel - Honorários, parcela 1/3 — João - NFS-e 2026/7"]
        );
        assert_eq!((cl.skipped_no_doc, cl.skipped_expenses), (2, 1));

        let bytes = cl_file(&cl.income[..1]);
        assert!(bytes.ends_with(b"\r\n"));
        assert!(bytes.contains(&0xE1), "á em Latin-1");
        assert!(!bytes.contains(&b'"'));
        assert!(String::from_utf8_lossy(&bytes).contains("1/3 - Jo"));
        assert_eq!(cl_text(&"x".repeat(300)).len(), 255);
    }
}

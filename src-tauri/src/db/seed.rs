//! Dados de demonstração (nomes fictícios, CPF/CNPJ e CNJ com DV válidos).
//! Datas são relativas a hoje, para o dashboard sempre parecer "vivo".

use chrono::{Datelike, Duration, Local, Months, NaiveDate};
use rusqlite::{params, Connection};
use serde::Serialize;

use crate::domain::{cnj, documents};
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize, Default, PartialEq, Eq)]
pub struct SeedReport {
    pub lawyers: usize,
    pub clients: usize,
    pub cases: usize,
    pub events: usize,
    pub tasks: usize,
    pub transactions: usize,
}

/// (título, prazo relativo, prioridade, status, processo idx, cliente idx)
type SeedTask = (
    &'static str,
    i64,
    &'static str,
    &'static str,
    Option<usize>,
    Option<usize>,
);
/// (dias atrás, processo idx, advogado idx, tipo, documento, classe, texto)
type SeedPublication = (
    i64,
    Option<usize>,
    usize,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);
/// (conta banco?, direção, valor, categoria, descrição, dia relativo, status, processo idx, cliente idx)
/// (dia do mês, direção, valor, categoria, descrição, cliente idx?)
type SeedRecurring = (
    u32,
    &'static str,
    i64,
    &'static str,
    &'static str,
    Option<usize>,
);
type SeedTx = (
    bool,
    &'static str,
    i64,
    &'static str,
    &'static str,
    i64,
    &'static str,
    Option<usize>,
    Option<usize>,
);

fn d(today: NaiveDate, offset_days: i64) -> String {
    (today + Duration::days(offset_days))
        .format("%Y-%m-%d")
        .to_string()
}

/// Há algo cadastrado (clientes, processos, tarefas, lançamentos ou advogados)?
pub fn has_data(conn: &Connection) -> AppResult<bool> {
    Ok(crate::db::maintenance::counts(conn)? != crate::db::maintenance::Counts::default())
}

pub fn seed_demo(conn: &mut Connection) -> AppResult<SeedReport> {
    seed_demo_at(conn, Local::now().date_naive())
}

pub fn seed_demo_at(conn: &mut Connection, today: NaiveDate) -> AppResult<SeedReport> {
    if has_data(conn)? {
        return Err(AppError::validation(
            "Já existem dados cadastrados. Os dados de demonstração só podem ser carregados em um banco vazio.",
        ));
    }
    let tx = conn.transaction()?;
    let mut rep = SeedReport::default();

    // ---- advogados
    // (nome, OAB, UF, sexo, estado civil, e-mail)
    let office = "Rua Boa Vista, 254, 9º andar, Centro, São Paulo/SP, CEP 01014-000";
    let lawyers = [
        (
            "Helena Duarte Carvalho",
            "245.118",
            "SP",
            "F",
            "casado",
            "helena@exemplo.adv.br",
        ),
        (
            "Rafael Moreira Lopes",
            "312.907",
            "SP",
            "M",
            "solteiro",
            "rafael@exemplo.adv.br",
        ),
        (
            "Camila Nogueira Pires",
            "198.443",
            "RJ",
            "F",
            "divorciado",
            "camila@exemplo.adv.br",
        ),
    ];
    let mut lawyer_ids = vec![];
    for (name, oab, uf, sex, marital, email) in lawyers {
        tx.execute(
            "INSERT INTO lawyers (name, oab, oab_uf, sex, marital_status, office_address, email)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![name, oab, uf, sex, marital, office, email],
        )?;
        lawyer_ids.push(tx.last_insert_rowid());
    }
    rep.lawyers = lawyer_ids.len();

    // ---- conta bancária extra
    tx.execute(
        "INSERT OR IGNORE INTO accounts (name, kind, opening_balance) VALUES ('Banco — Conta PJ', 'bank', 1500000)",
        [],
    )?;
    let bank_id: i64 = tx.query_row(
        "SELECT id FROM accounts WHERE name = 'Banco — Conta PJ'",
        [],
        |r| r.get(0),
    )?;
    let cash_id: i64 = tx.query_row(
        "SELECT id FROM accounts WHERE kind = 'cash' ORDER BY id LIMIT 1",
        [],
        |r| r.get(0),
    )?;

    // ---- clientes: (tipo, nome, base do documento, e-mail, telefone, cidade, UF, CEP)
    let clients = [
        (
            "PF",
            "Maria Aparecida Santos",
            "123456789",
            "maria.santos@email.com",
            "11987654321",
            "São Paulo",
            "SP",
            "01310100",
        ),
        (
            "PF",
            "João Pedro Oliveira",
            "234567891",
            "joao.oliveira@email.com",
            "11976543210",
            "Campinas",
            "SP",
            "13010000",
        ),
        (
            "PF",
            "Ana Beatriz Costa",
            "345678912",
            "ana.costa@email.com",
            "21998765432",
            "Rio de Janeiro",
            "RJ",
            "20040002",
        ),
        (
            "PF",
            "Carlos Eduardo Lima",
            "456789123",
            "carlos.lima@email.com",
            "31991234567",
            "Belo Horizonte",
            "MG",
            "30130010",
        ),
        (
            "PF",
            "Fernanda Ribeiro Alves",
            "567891234",
            "fernanda.alves@email.com",
            "41999887766",
            "Curitiba",
            "PR",
            "80010000",
        ),
        (
            "PF",
            "Roberto Carlos Ferreira",
            "678912345",
            "",
            "11955554444",
            "Santos",
            "SP",
            "11010000",
        ),
        (
            "PF",
            "Luciana Martins Rocha",
            "789123456",
            "luciana.rocha@email.com",
            "51988776655",
            "Porto Alegre",
            "RS",
            "90010000",
        ),
        (
            "PJ",
            "Padaria Pão Dourado Ltda",
            "123456780001",
            "contato@paodourado.com.br",
            "1133334444",
            "São Paulo",
            "SP",
            "04538132",
        ),
        (
            "PJ",
            "TechSul Sistemas S.A.",
            "987654320001",
            "juridico@techsul.com.br",
            "4830301234",
            "Florianópolis",
            "SC",
            "88010000",
        ),
        (
            "PJ",
            "Construtora Horizonte Ltda",
            "45ABC6780001",
            "adm@horizonte.eng.br",
            "6132225555",
            "Brasília",
            "DF",
            "70040010",
        ),
    ];
    // dados de qualificação das pessoas físicas, na mesma ordem: (sexo, nacionalidade, estado civil, profissão, órgão do RG)
    let quali = [
        ("F", "brasileiro", "casado", "professora", "SSP/SP"),
        ("M", "brasileiro", "solteiro", "motorista", "SSP/SP"),
        (
            "F",
            "brasileiro",
            "uniao_estavel",
            "enfermeira",
            "DETRAN/RJ",
        ),
        ("M", "português", "casado", "comerciante", "SSP/MG"),
        ("F", "brasileiro", "divorciado", "arquiteta", "SESP/PR"),
        ("M", "brasileiro", "viuvo", "aposentado", "SSP/SP"),
        (
            "F",
            "brasileiro",
            "solteiro",
            "analista de sistemas",
            "SSP/RS",
        ),
    ];
    let mut client_ids = vec![];
    for (i, (kind, name, base, email, phone, city, uf, cep)) in clients.iter().enumerate() {
        let q = quali.get(i).filter(|_| *kind == "PF");
        let rg = q.map(|_| {
            format!(
                "{}.{:03}.{:03}-{}",
                12 + i,
                345 + i * 7,
                678 - i * 11,
                i % 10
            )
        });
        let doc = if *kind == "PF" {
            documents::cpf_from_base(base)
        } else {
            documents::cnpj_from_base(base)
        };
        let email = (!email.is_empty()).then_some(*email);
        tx.execute(
            "INSERT INTO clients (kind, name, cpf_cnpj, email, phone, address, cep, city, state, notes, created_at,
                                  sex, nationality, marital_status, profession, rg, rg_issuer)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            params![
                kind,
                name,
                doc,
                email,
                phone,
                format!("Rua Exemplo, {}", 100 + i * 37),
                cep,
                city,
                uf,
                (i % 3 == 0).then_some("Cliente indicado por parceiro."),
                format!("{}T09:00:00", d(today, -200 + i as i64 * 15)),
                q.map(|q| q.0),
                q.map(|q| q.1),
                q.map(|q| q.2),
                q.map(|q| q.3),
                rg,
                q.map(|q| q.4),
            ],
        )?;
        let id = tx.last_insert_rowid();
        if *kind == "PF" {
            // aniversários espalhados: o 1º faz hoje, o 2º em 3 dias (aparecem no painel)
            let shift = [0i64, 3, 40, 95, 150, 210, 260, 320][i % 8];
            let age = 28 + (i as i32 * 7) % 40;
            let next = today + Duration::days(shift);
            let birth = next
                .with_year(next.year() - age)
                .or_else(|| (next - Duration::days(1)).with_year(next.year() - age));
            tx.execute(
                "UPDATE clients SET birth_date = ?1 WHERE id = ?2",
                params![birth.map(|b| b.format("%Y-%m-%d").to_string()), id],
            )?;
        } else {
            tx.execute(
                "UPDATE clients SET rep_name = ?1, rep_role = ?2, rep_sex = ?3, rep_nationality = 'brasileiro',
                        rep_marital_status = 'casado', rep_profession = ?8, rep_cpf = ?4,
                        rep_rg = ?5, rep_rg_issuer = 'SSP/DF', rep_address = ?6
                 WHERE id = ?7",
                params![
                    if i % 2 == 0 { "Marcos Tavares Lima" } else { "Renata Siqueira Prado" },
                    if i % 2 == 0 { "sócio-administrador" } else { "sócia-administradora" },
                    if i % 2 == 0 { "M" } else { "F" },
                    documents::cpf_from_base(&format!("{:09}", 731_204_560 + i * 13)),
                    format!("{}.456.789-0", 20 + i),
                    format!("Rua Exemplo, {}, {city}/{uf}, CEP {}-{}", 500 + i * 11, &cep[..5], &cep[5..]),
                    id,
                    if i % 2 == 0 { "empresário" } else { "empresária" }
                ],
            )?;
        }
        client_ids.push(id);
    }
    rep.clients = client_ids.len();

    // ---- processos: (cliente idx, seq, J, TR, origem, tribunal, área, status, parte contrária, valor, aberto há N dias)
    #[rustfmt::skip]
    let cases = [
        (0, "1012345", "8", "26", "0100", "TJSP — 3ª Vara Cível do Foro Central", "Consumidor", "Ativo", "Banco Alfa S.A.", 4_500_000, 180),
        (0, "1023456", "8", "26", "0002", "TJSP — 1ª Vara de Família", "Família", "Encerrado", "José Santos", 0, 600),
        (1, "1000789", "5", "15", "0001", "TRT-15 — 1ª Vara do Trabalho de Campinas", "Trabalhista", "Ativo", "Mercado Bom Preço Ltda", 8_750_000, 150),
        (2, "5001234", "4", "02", "5101", "TRF-2 — 5ª Vara Federal Previdenciária", "Previdenciário", "Ativo", "INSS", 6_300_000, 320),
        (3, "1004567", "8", "13", "0024", "TJMG — 12ª Vara Cível de BH", "Cível", "Suspenso", "Imobiliária Central", 12_000_000, 260),
        (4, "0001122", "8", "16", "0001", "TJPR — 2ª Vara Criminal de Curitiba", "Criminal", "Ativo", "Ministério Público do PR", 0, 90),
        (5, "1007788", "8", "26", "0562", "TJSP — 4ª Vara Cível de Santos", "Cível", "Arquivado", "Auto Peças Litoral", 1_850_000, 900),
        (6, "5009876", "8", "21", "0001", "TJRS — 7ª Vara de Família", "Família", "Ativo", "Marcos Rocha", 0, 60),
        (7, "1011223", "8", "26", "0100", "TJSP — 2ª Vara Empresarial", "Empresarial", "Ativo", "Farinhas do Sul Ltda", 23_000_000, 120),
        (7, "1002244", "5", "02", "0040", "TRT-2 — 40ª Vara do Trabalho de SP", "Trabalhista", "Ativo", "Ex-funcionário (reclamante)", 3_400_000, 45),
        (8, "5003344", "4", "04", "7200", "TRF-4 — 2ª Vara Federal de Florianópolis", "Tributário", "Ativo", "União Federal (Fazenda Nacional)", 54_000_000, 400),
        (9, "0705566", "8", "07", "0001", "TJDFT — 5ª Vara Cível de Brasília", "Cível", "Ativo", "Condomínio Solar", 9_800_000, 30),
        (9, "0712233", "8", "07", "0015", "TJDFT — Vara do Meio Ambiente", "Ambiental", "Ativo", "Ministério Público do DF", 15_000_000, 75),
        (5, "0009911", "8", "26", "0562", "TJSP — Juizado Especial Cível de Santos", "JEC", "Ativo", "Operadora Fone Fácil S.A.", 1_200_000, 40),
    ];
    let mut case_ids = vec![];
    let case_client: Vec<usize> = cases.iter().map(|c| c.0).collect();
    for (i, (ci, seq, j, tr, origin, court, area, status, opp, value, ago)) in
        cases.iter().enumerate()
    {
        let ago = i64::from(*ago);
        // O ano do número CNJ é o ano da distribuição.
        let year = (today - Duration::days(ago)).year().to_string();
        let dv = cnj::check_digits(seq, &year, j, tr, origin);
        let number = format!("{seq}{dv}{year}{j}{tr}{origin}");
        let closed = matches!(*status, "Encerrado" | "Arquivado").then(|| d(today, -ago / 4));
        tx.execute(
            "INSERT INTO cases (client_id, number, court, area, status, opposing_party, value_claim, opened_at,
                                closed_at, lawyer_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                client_ids[*ci],
                number,
                court,
                area,
                status,
                opp,
                (*value > 0).then_some(*value),
                d(today, -ago),
                closed,
                lawyer_ids[i % lawyer_ids.len()],
            ],
        )?;
        let case_id = tx.last_insert_rowid();
        case_ids.push(case_id);

        let events: [(&str, &str, i64); 3] = [
            ("Distribuição", "Petição inicial distribuída.", -ago),
            ("Despacho", "Cite-se a parte requerida.", -ago + 12),
            ("Audiência", "Audiência de conciliação designada.", -ago / 2),
        ];
        for (kind, desc, off) in events {
            tx.execute(
                "INSERT INTO case_events (case_id, date, kind, description) VALUES (?1, ?2, ?3, ?4)",
                params![case_id, d(today, off), kind, desc],
            )?;
            rep.events += 1;
        }
    }
    // procedimentos extrajudiciais: (cliente idx, protocolo, órgão/cartório, área, parte, aberto há N dias)
    let extra = [
        (
            4,
            "Livro 312, fls. 45",
            "2º Tabelionato de Notas de Curitiba",
            "Família",
            "Paulo Alves (ex-cônjuge)",
            20,
        ),
        (
            8,
            "SEI 10880.012345/2026-11",
            "Receita Federal — DRJ Florianópolis",
            "Administrativo",
            "Receita Federal",
            110,
        ),
    ];
    for (i, (ci, number, court, area, opp, ago)) in extra.iter().enumerate() {
        tx.execute(
            "INSERT INTO cases (client_id, kind, number, court, area, status, opposing_party, opened_at, lawyer_id)
             VALUES (?1, 'Extrajudicial', ?2, ?3, ?4, 'Ativo', ?5, ?6, ?7)",
            params![
                client_ids[*ci],
                number,
                court,
                area,
                opp,
                d(today, -i64::from(*ago)),
                lawyer_ids[i % lawyer_ids.len()],
            ],
        )?;
        case_ids.push(tx.last_insert_rowid());
    }
    rep.cases = case_ids.len();

    // ---- tarefas: (título, prazo relativo, prioridade, status, processo idx?, cliente idx?)
    #[rustfmt::skip]
    let tasks: [SeedTask; 15] = [
        ("Protocolar contestação", 0, "Urgente", "Pendente", Some(0), None),
        ("Ligar para cliente sobre acordo", 0, "Alta", "Em andamento", Some(2), None),
        ("Revisar cálculo trabalhista", 1, "Alta", "Pendente", Some(9), None),
        ("Juntar documentos do INSS", -2, "Alta", "Pendente", Some(3), None),
        ("Preparar audiência de conciliação", 3, "Média", "Pendente", Some(11), None),
        ("Enviar contrato de honorários", -1, "Média", "Pendente", None, Some(8)),
        ("Recolher custas de apelação", 5, "Alta", "Pendente", Some(8), None),
        ("Reunião inicial com cliente", 2, "Média", "Pendente", None, Some(6)),
        ("Memoriais — processo tributário", 10, "Média", "Pendente", Some(10), None),
        ("Atualizar planilha de prazos", 7, "Baixa", "Pendente", None, None),
        ("Responder e-mail do cliente", -5, "Baixa", "Concluída", None, Some(1)),
        ("Petição de habilitação", -10, "Média", "Concluída", Some(5), None),
        ("Solicitar certidão de objeto e pé", 14, "Baixa", "Pendente", Some(4), None),
        ("Agendar perícia", 4, "Alta", "Em andamento", Some(3), None),
        ("Conferir publicação no DJe", 0, "Média", "Pendente", Some(7), None),
    ];
    // hora e lembrete de algumas tarefas: (índice, hora, antecedência em minutos).
    // Só prazos a partir de depois de amanhã têm lembrete, para não disparar avisos ao carregar.
    let timed: [(usize, &str, Option<i64>); 7] = [
        (0, "17:00", None),
        (14, "09:00", None),
        (4, "14:00", Some(1440)),
        (7, "10:00", Some(60)),
        (6, "17:00", Some(1440)),
        (8, "18:00", Some(10080)),
        (13, "09:30", None),
    ];
    for (i, (title, due, prio, status, case_idx, client_idx)) in tasks.iter().enumerate() {
        let (time, reminder) = timed
            .iter()
            .find(|(j, ..)| *j == i)
            .map_or((None, None), |(_, t, r)| (Some(*t), *r));
        tx.execute(
            "INSERT INTO tasks (title, due_date, priority, status, case_id, client_id, assigned_to,
                                due_time, reminder_minutes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                title,
                d(today, *due),
                prio,
                status,
                case_idx.map(|c| case_ids[c]),
                // tarefa de processo herda o cliente do processo (como na validação do app)
                client_idx
                    .or(case_idx.map(|c| case_client[c]))
                    .map(|c| client_ids[c]),
                lawyer_ids[i % lawyer_ids.len()],
                time,
                reminder,
            ],
        )?;
    }
    rep.tasks = tasks.len();

    // ---- lançamentos: (conta banco?, direção, valor, categoria, descrição, dia relativo, status, processo idx?, cliente idx?)
    #[rustfmt::skip]
    let txs: [SeedTx; 15] = [
        (true, "in", 500_000, "Honorários", "Honorários iniciais", -60, "Recebido", Some(0), Some(0)),
        (true, "in", 350_000, "Honorários", "Parcela 1/3", -40, "Recebido", Some(2), Some(1)),
        (true, "in", 350_000, "Honorários", "Parcela 2/3", -10, "Previsto", Some(2), Some(1)),
        (true, "in", 350_000, "Honorários", "Parcela 3/3", 20, "Previsto", Some(2), Some(1)),
        (true, "in", 800_000, "Honorários", "Honorários contratuais", -25, "Recebido", Some(8), Some(7)),
        (true, "in", 1_200_000, "Honorários", "Êxito parcial", 15, "Previsto", Some(10), Some(8)),
        (true, "in", 250_000, "Honorários", "Consulta + parecer", -5, "Recebido", None, Some(9)),
        (false, "in", 45_000, "Reembolso de custas", "Reembolso de custas", -3, "Recebido", Some(4), Some(3)),
        (true, "in", 600_000, "Honorários", "Honorários — família", 8, "Previsto", Some(7), Some(6)),
        (true, "in", 300_000, "Honorários", "Honorários iniciais", -15, "Recebido", Some(5), Some(4)),
        (false, "out", 18_750, "Custas processuais", "Guia de custas iniciais", -55, "Pago", Some(0), Some(0)),
        (false, "out", 32_400, "Custas processuais", "Preparo de apelação", 5, "Previsto", Some(8), Some(7)),
        (false, "out", 12_350, "Material de escritório", "Papel, toner e envelopes", -6, "Pago", None, None),
        (false, "out", 9_800, "Outras despesas", "Deslocamento para audiência", -2, "Pago", Some(2), Some(1)),
        (true, "in", 150_000, "Outras receitas", "Palestra em associação comercial", -30, "Recebido", None, None),
    ];
    for (use_bank, dir, amount, cat, desc, off, status, case_idx, client_idx) in txs {
        tx.execute(
            "INSERT INTO transactions (account_id, direction, amount_cents, category, description, date, case_id,
                                       client_id, status, payment_method)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                if use_bank { bank_id } else { cash_id },
                dir,
                amount,
                cat,
                desc,
                d(today, off),
                case_idx.map(|c| case_ids[c]),
                client_idx.map(|c| client_ids[c]),
                status,
                if use_bank { "PIX" } else { "Dinheiro" },
            ],
        )?;
    }
    rep.transactions = txs.len();

    // ---- contratos: as parcelas 1/3..3/3 e os honorários contratuais viram contratos de verdade
    tx.execute(
        "INSERT INTO contracts (client_id, case_id, description, total_cents, payment_kind, installments, signed_at)
         VALUES (?1, ?2, 'Honorários contratuais', 1050000, 'parcelado', 3, ?3)",
        params![client_ids[1], case_ids[2], d(today, -40)],
    )?;
    tx.execute(
        "UPDATE transactions SET contract_id = ?1, installment_no = CAST(substr(description, 9, 1) AS INTEGER),
                description = 'Honorários contratuais — parcela ' || substr(description, 9)
         WHERE description LIKE 'Parcela _/3' AND client_id = ?2",
        params![tx.last_insert_rowid(), client_ids[1]],
    )?;
    tx.execute(
        "INSERT INTO contracts (client_id, case_id, description, total_cents, payment_kind, installments, signed_at)
         VALUES (?1, ?2, 'Honorários contratuais', 800000, 'avista', 1, ?3)",
        params![client_ids[7], case_ids[8], d(today, -25)],
    )?;
    tx.execute(
        "UPDATE transactions SET contract_id = ?1, installment_no = 1, description = 'Honorários contratuais — à vista'
         WHERE description = 'Honorários contratuais' AND client_id = ?2",
        params![tx.last_insert_rowid(), client_ids[7]],
    )?;
    // ---- publicações do DJEN (fictícias, para conhecer a aba Andamentos sem internet)
    #[rustfmt::skip]
    let pubs: [SeedPublication; 5] = [
        (-1, Some(0), 0, "Intimação", "Despacho", "Procedimento Comum Cível",
         "Vistos. Manifeste-se a parte autora, no prazo de 15 (quinze) dias, sobre a contestação e documentos juntados. Intime-se."),
        (-2, Some(2), 2, "Intimação", "Decisão", "Ação Trabalhista — Rito Ordinário",
         "Designo audiência de instrução para data a ser oportunamente informada. Ficam as partes intimadas para, no prazo de 5 (cinco) dias, apresentar rol de testemunhas."),
        (-3, Some(8), 2, "Intimação", "Sentença", "Procedimento Comum Cível",
         "Ante o exposto, JULGO PROCEDENTE o pedido, com resolução do mérito (art. 487, I, do CPC). Custas e honorários pela ré, fixados em 10% do valor da condenação. P.R.I."),
        (-6, Some(13), 1, "Intimação", "Ato ordinatório", "Procedimento do Juizado Especial Cível",
         "Nos termos da Portaria do Juízo, fica a parte autora intimada a recolher as custas da diligência do oficial de justiça, no prazo de 5 (cinco) dias."),
        (-9, None, 1, "Edital", "Edital", "Inventário",
         "EDITAL DE CITAÇÃO, com prazo de 30 (trinta) dias, dos interessados ausentes, incertos e desconhecidos, expedido nos autos do inventário em epígrafe."),
    ];
    for (i, (ago, case_idx, lawyer_idx, kind, doc, class, text)) in pubs.iter().enumerate() {
        let (number, court): (String, String) = match case_idx {
            Some(c) => tx.query_row(
                "SELECT number, court FROM cases WHERE id = ?1",
                [case_ids[*c]],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?,
            None => (
                {
                    let year = today.year().to_string();
                    let dv = cnj::check_digits("1004321", &year, "8", "26", "0100");
                    format!("1004321{dv}{year}8260100")
                },
                "TJSP — 2ª Vara da Família e Sucessões do Foro Central".to_string(),
            ),
        };
        let (tribunal, organ) = court.split_once(" — ").unwrap_or(("TJSP", court.as_str()));
        // `ago` dias úteis antes de hoje
        let mut date = today;
        for _ in 0..-*ago {
            date -= Duration::days(1);
            while date.weekday().number_from_monday() > 5 {
                date -= Duration::days(1);
            }
        }
        tx.execute(
            "INSERT INTO publications (djen_id, hash, date, court, organ, kind, doc_type, class_name,
                case_number, text, parties, lawyers_text, read_at)
             VALUES (?1, NULL, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, '[]', '[]', ?10)",
            params![
                900_000_001 + i as i64,
                date.format("%Y-%m-%d").to_string(),
                tribunal.replace("TRT-", "TRT").replace("TRF-", "TRF"),
                organ,
                kind,
                doc,
                class,
                number,
                format!("[DEMONSTRAÇÃO] {text}"),
                (i >= 3).then(|| format!("{}T10:00:00", date.format("%Y-%m-%d"))),
            ],
        )?;
        tx.execute(
            "INSERT INTO publication_lawyers (publication_id, lawyer_id) VALUES (?1, ?2)",
            params![tx.last_insert_rowid(), lawyer_ids[*lawyer_idx]],
        )?;
    }

    // NFS-e nos honorários já recebidos de clientes
    tx.execute(
        "UPDATE transactions SET nfse_number = substr(date, 1, 4) || '/' || printf('%04d', id)
         WHERE direction = 'in' AND status = 'Recebido' AND category = 'Honorários' AND client_id IS NOT NULL",
        [],
    )?;

    // ---- recorrentes: um de cada por mês, de 11 meses atrás até o mês que vem.
    // Até hoje ficam realizados; depois, previstos. Assim o gráfico de 12 meses tem histórico.
    #[rustfmt::skip]
    let monthly: [SeedRecurring; 5] = [
        (5, "in", 180_000, "Honorários", "Mensalidade consultiva", Some(7)),
        (5, "out", 650_000, "Salários", "Folha — assistente e estagiário", None),
        (8, "out", 89_900, "Software e assinaturas", "Assinatura de pesquisa jurisprudencial", None),
        (10, "out", 450_000, "Aluguel", "Aluguel do escritório", None),
        (20, "out", 215_000, "Impostos", "DAS Simples Nacional", None),
    ];
    // Honorários avulsos dos meses mais antigos (os dois últimos meses já têm lançamentos acima).
    const FEES: [i64; 10] = [
        1_450_000, 1_820_000, 1_290_000, 2_150_000, 1_600_000, 1_380_000, 1_940_000, 1_520_000,
        1_760_000, 1_480_000,
    ];
    let first = today.with_day(1).unwrap_or(today);
    for k in -1i32..=11 {
        let month = if k >= 0 {
            first.checked_sub_months(Months::new(k as u32))
        } else {
            first.checked_add_months(Months::new(1))
        };
        let Some(month) = month else { continue };
        let mut items: Vec<SeedRecurring> = monthly.to_vec();
        if (2..=11).contains(&k) {
            let i = (k - 2) as usize;
            items.push((
                15,
                "in",
                FEES[i],
                "Honorários",
                "Honorários — consultoria e êxito",
                Some(i % client_ids.len()),
            ));
        }
        for (day, dir, amount, cat, desc, client) in items {
            let date = month.with_day(day).unwrap_or(month);
            let status = match (date <= today, dir) {
                (false, _) => "Previsto",
                (true, "in") => "Recebido",
                (true, _) => "Pago",
            };
            tx.execute(
                "INSERT INTO transactions (account_id, direction, amount_cents, category, description, date,
                                           client_id, status, payment_method)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'PIX')",
                params![
                    bank_id,
                    dir,
                    amount,
                    cat,
                    desc,
                    date.format("%Y-%m-%d").to_string(),
                    client.map(|c| client_ids[c]),
                    status
                ],
            )?;
            rep.transactions += 1;
        }
    }

    tx.commit()?;
    Ok(rep)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    #[test]
    fn recurring_entries_once_per_month() {
        let db = Db::open_in_memory().unwrap();
        let mut c = db.conn().unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        seed_demo_at(&mut c, today).unwrap();
        // um aluguel por mês, de jan/2026 a jan/2027; até hoje pago, depois previsto
        let rents: Vec<(String, String)> = c
            .prepare("SELECT substr(date, 1, 7), status FROM transactions WHERE category = 'Aluguel' ORDER BY date")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(rents.len(), 13);
        assert_eq!(rents[0], ("2026-01".to_string(), "Pago".to_string()));
        assert_eq!(
            rents[11],
            ("2026-12".to_string(), "Previsto".to_string()),
            "dia 10 ainda não chegou"
        );
        // o escritório fecha o ano no azul
        let cash = crate::db::finance::list_accounts(&c, false)
            .unwrap()
            .iter()
            .map(|a| a.balance.current)
            .sum::<i64>();
        assert!(cash > 0, "saldo {cash}");
        let o = crate::db::dashboard::overview(&c, "2026-12-03").unwrap();
        let past = &o.monthly[..o.monthly.len() - 1];
        assert!(
            past.iter().all(|m| m.income > 0 && m.expense > 0),
            "meses anteriores têm movimento"
        );
    }

    #[test]
    fn seeds_valid_data_once() {
        let db = Db::open_in_memory().unwrap();
        let mut c = db.conn().unwrap();
        let rep = seed_demo_at(&mut c, NaiveDate::from_ymd_opt(2026, 6, 15).unwrap()).unwrap();
        assert_eq!(rep.clients, 10);
        assert!(rep.cases >= 10 && rep.tasks >= 10 && rep.transactions >= 10);
        // contratos: parcelas ligadas e somando o total
        let (contracts, bad): (i64, i64) = c
            .query_row(
                "SELECT COUNT(*), SUM(ct.total_cents <> (SELECT SUM(amount_cents) FROM transactions t WHERE t.contract_id = ct.id)
                                   OR ct.installments <> (SELECT COUNT(*) FROM transactions t WHERE t.contract_id = ct.id))
                 FROM contracts ct",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((contracts, bad), (2, 0));
        // publicações de demonstração: todas ligadas a advogados, 4 a processos cadastrados
        let pubs = crate::db::publications::list(&c, &Default::default()).unwrap();
        assert_eq!(pubs.len(), 5);
        assert_eq!(pubs.iter().filter(|p| p.case_id.is_some()).count(), 4);
        assert!(pubs.iter().all(|p| p.lawyers.len() == 1));

        let mut stmt = c.prepare("SELECT kind, cpf_cnpj FROM clients").unwrap();
        let docs: Vec<(String, String)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        drop(stmt);
        for (kind, doc) in docs {
            assert!(documents::is_valid_for_kind(&kind, &doc), "{kind} {doc}");
        }
        let mut stmt = c
            .prepare(
                "SELECT number FROM cases WHERE kind = 'Judicial'
                     UNION ALL SELECT case_number FROM publications WHERE case_number IS NOT NULL",
            )
            .unwrap();
        let nums: Vec<String> = stmt
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        drop(stmt);
        for n in nums {
            assert!(cnj::is_valid(&n), "{n}");
        }

        let mismatched: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM tasks t JOIN cases k ON k.id = t.case_id
                 WHERE t.client_id IS NOT k.client_id",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            mismatched, 0,
            "tarefa de processo deve ter o cliente do processo"
        );

        // segunda vez é recusada
        // qualificações completas: nenhum campo faltando nos exemplos
        let pf: Vec<i64> = c
            .prepare("SELECT id FROM clients")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        for id in pf {
            let q = crate::db::clients::qualification(&c, id).unwrap();
            let allowed: &[&str] = if q.text.contains("Roberto") {
                &["e-mail"]
            } else {
                &[]
            };
            assert_eq!(q.missing, allowed, "{}", q.text);
        }
        for l in crate::db::lawyers::list(&c, true).unwrap() {
            assert!(crate::db::lawyers::qualification(&c, l.id)
                .unwrap()
                .missing
                .is_empty());
        }
        let extra: i64 = c
            .query_row(
                "SELECT COUNT(*) FROM cases WHERE kind = 'Extrajudicial'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(extra, 2);

        // lembretes de exemplo: nenhum dispara ao carregar, todos disparam nos próximos dias
        let now = NaiveDate::from_ymd_opt(2026, 6, 15)
            .unwrap()
            .and_hms_opt(23, 59, 0)
            .unwrap();
        assert!(crate::reminders::take_due(&c, now).unwrap().is_empty());
        let fired: usize = (1..=10)
            .map(|d| {
                crate::reminders::take_due(&c, now + Duration::days(d))
                    .unwrap()
                    .len()
            })
            .sum();
        assert_eq!(fired, 4);
        assert!(seed_demo(&mut c).is_err());
    }
}

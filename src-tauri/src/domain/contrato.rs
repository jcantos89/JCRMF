//! Contrato de honorários: preço (tributos e juros do parcelamento), valor por extenso e o texto
//! completo do contrato de prestação de serviços advocatícios, pronto para colar.
//!
//! Funções puras: recebem dados já gravados e devolvem números ou texto.

use chrono::NaiveDate;

use super::money::format_brl;

/// IBS/CBS sobre os honorários: 7,35% (em pontos-base, 1% = 100).
pub const IBS_CBS_BP: i64 = 735;
/// Contribuição previdenciária sobre os honorários: 11%.
pub const INSS_BP: i64 = 1100;
/// Juros simples do parcelamento: 1% ao mês.
pub const INSTALLMENT_INTEREST_BP: i64 = 100;
/// Índices de correção aceitos na cláusula de mora ("" = sem correção).
pub const LATE_INDEXES: [&str; 4] = ["IPCA", "INPC", "IGP-M", ""];

/// `bp` pontos-base de `cents`, arredondando para o centavo mais próximo.
fn pct(cents: i64, bp: i64) -> i64 {
    (cents * bp + 5_000).div_euclid(10_000)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize)]
pub struct Price {
    /// Honorários.
    pub fee: i64,
    pub ibs_cbs: i64,
    pub inss: i64,
    /// Honorários + tributos.
    pub base: i64,
    /// Juros do parcelamento.
    pub interest: i64,
    /// Preço final ao cliente (soma das parcelas).
    pub total: i64,
}

/// Preço final: tributos calculados sobre os honorários e somados; no parcelamento com juros,
/// juros simples de `interest_bp` ao mês sobre o valor, pelo número de parcelas
/// (R$ 12.000 em 12× a 1% → R$ 13.440, 12 de R$ 1.120).
pub fn price(fee: i64, ibs_cbs: bool, inss: bool, installments: i64, interest_bp: i64) -> Price {
    let ibs_cbs = if ibs_cbs { pct(fee, IBS_CBS_BP) } else { 0 };
    let inss = if inss { pct(fee, INSS_BP) } else { 0 };
    let base = fee + ibs_cbs + inss;
    let interest = if installments > 1 {
        pct(base, interest_bp * installments)
    } else {
        0
    };
    Price {
        fee,
        ibs_cbs,
        inss,
        base,
        interest,
        total: base + interest,
    }
}

// ------------------------------------------------------------ por extenso

const UNITS: [&str; 20] = [
    "zero",
    "um",
    "dois",
    "três",
    "quatro",
    "cinco",
    "seis",
    "sete",
    "oito",
    "nove",
    "dez",
    "onze",
    "doze",
    "treze",
    "quatorze",
    "quinze",
    "dezesseis",
    "dezessete",
    "dezoito",
    "dezenove",
];
const TENS: [&str; 10] = [
    "",
    "",
    "vinte",
    "trinta",
    "quarenta",
    "cinquenta",
    "sessenta",
    "setenta",
    "oitenta",
    "noventa",
];
const HUNDREDS: [&str; 10] = [
    "",
    "cento",
    "duzentos",
    "trezentos",
    "quatrocentos",
    "quinhentos",
    "seiscentos",
    "setecentos",
    "oitocentos",
    "novecentos",
];

/// 1..=999 por extenso.
fn below_thousand(n: u64) -> String {
    if n == 100 {
        return "cem".into();
    }
    let (h, rest) = (n / 100, n % 100);
    let mut parts: Vec<String> = Vec::new();
    if h > 0 {
        parts.push(HUNDREDS[h as usize].into());
    }
    if rest > 0 {
        if rest < 20 {
            parts.push(UNITS[rest as usize].into());
        } else {
            let (t, u) = (rest / 10, rest % 10);
            parts.push(TENS[t as usize].into());
            if u > 0 {
                parts.push(UNITS[u as usize].into());
            }
        }
    }
    parts.join(" e ")
}

/// Número inteiro por extenso ("mil duzentos e trinta e quatro", "dois milhões e quinhentos mil").
pub fn number_words(n: u64) -> String {
    if n == 0 {
        return "zero".into();
    }
    let groups = [
        (n / 1_000_000_000, "bilhão", "bilhões"),
        ((n / 1_000_000) % 1000, "milhão", "milhões"),
        ((n / 1000) % 1000, "mil", "mil"),
        (n % 1000, "", ""),
    ];
    let nonzero: Vec<_> = groups.iter().filter(|(g, _, _)| *g > 0).collect();
    let mut out = String::new();
    for (i, (g, one, many)) in nonzero.iter().enumerate() {
        let text = match (*one, *g) {
            ("mil", 1) => "mil".to_string(),
            ("", _) => below_thousand(*g),
            (_, 1) => format!("um {one}"),
            _ => format!("{} {many}", below_thousand(*g)),
        };
        if i > 0 {
            let last = i == nonzero.len() - 1;
            out.push_str(if *g < 100 || *g % 100 == 0 {
                " e "
            } else if last {
                " "
            } else {
                ", "
            });
        }
        out.push_str(&text);
    }
    out
}

/// Valor em reais por extenso: "um mil reais" não; "mil reais", "um milhão de reais",
/// "dez mil e quinhentos reais e trinta centavos", "cinquenta centavos".
pub fn money_words(cents: i64) -> String {
    let cents = cents.unsigned_abs();
    let (reais, c) = (cents / 100, cents % 100);
    let mut out = String::new();
    if reais > 0 {
        out.push_str(&number_words(reais));
        let de = if reais % 1_000_000 == 0 { " de" } else { "" };
        out.push_str(if reais == 1 { " real" } else { "" });
        if reais != 1 {
            out.push_str(&format!("{de} reais"));
        }
    }
    if c > 0 {
        if reais > 0 {
            out.push_str(" e ");
        }
        out.push_str(&number_words(c));
        out.push_str(if c == 1 { " centavo" } else { " centavos" });
    }
    if out.is_empty() {
        out.push_str("zero real");
    }
    out
}

/// "R$ 10.000,00 (dez mil reais)".
pub fn brl_full(cents: i64) -> String {
    format!("{} ({})", format_brl(cents), money_words(cents))
}

/// "10% (dez por cento)", "7,35%", "0,5%".
pub fn percent(bp: i64) -> String {
    if bp % 100 == 0 {
        format!(
            "{}% ({} por cento)",
            bp / 100,
            number_words((bp / 100) as u64)
        )
    } else {
        let s = format!("{},{:02}", bp / 100, bp % 100);
        format!("{}%", s.trim_end_matches('0'))
    }
}

// ------------------------------------------------------------ texto do contrato

pub struct CaseRef<'a> {
    pub judicial: bool,
    /// Já formatado (CNJ com máscara).
    pub number: Option<&'a str>,
    pub court: Option<&'a str>,
    pub opposing: Option<&'a str>,
}

pub struct Agreement<'a> {
    /// "PF" | "PJ"
    pub client_kind: &'a str,
    pub client_sex: Option<&'a str>,
    pub client_name: &'a str,
    pub client_qualification: &'a str,
    /// PJ: "Nome — cargo" de quem assina.
    pub client_signer: Option<&'a str>,
    pub lawyer_sex: Option<&'a str>,
    pub lawyer_name: &'a str,
    pub lawyer_qualification: &'a str,
    /// Serviços contratados (texto livre). Vazio: deriva do processo ou usa `fallback_object`.
    pub object: Option<&'a str>,
    /// Descrição do contrato (usada só quando não há objeto nem processo).
    pub fallback_object: &'a str,
    pub case: Option<CaseRef<'a>>,
    pub price: Price,
    pub installments: i64,
    pub interest_bp: i64,
    /// (vencimento, valor) de cada parcela.
    pub parcels: &'a [(NaiveDate, i64)],
    pub payment_method: Option<&'a str>,
    pub late_fine_bp: i64,
    pub late_interest_bp: i64,
    /// "" = sem correção monetária.
    pub late_index: &'a str,
    pub forum: Option<&'a str>,
    /// "São Paulo/SP, 30 de dezembro de 2026."
    pub place_date: &'a str,
}

fn pick(sex: Option<&str>, m: &str, f: &str, both: &str) -> String {
    match sex {
        Some("M") => m,
        Some("F") => f,
        _ => both,
    }
    .to_string()
}

fn signature_line(name: &str, extra: Option<&str>, role: &str) -> String {
    let name = name.trim().to_uppercase();
    let line = "_".repeat(name.chars().count().clamp(30, 60));
    let mut s = format!("{line}\n{name}");
    if let Some(e) = extra.map(str::trim).filter(|e| !e.is_empty()) {
        s.push_str(&format!("\np.p. {e}"));
    }
    s.push_str(&format!("\n{role}"));
    s
}

/// Texto completo do contrato de prestação de serviços advocatícios e honorários.
pub fn fee_agreement(a: &Agreement<'_>) -> String {
    let cs = if a.client_kind == "PJ" {
        Some("F")
    } else {
        a.client_sex.filter(|s| *s == "M" || *s == "F")
    };
    let ls = a.lawyer_sex.filter(|s| *s == "M" || *s == "F");
    let contratante = |cap: bool| {
        let s = pick(cs, "o CONTRATANTE", "a CONTRATANTE", "o(a) CONTRATANTE");
        if cap {
            capitalize(&s)
        } else {
            s
        }
    };
    let contratado = |cap: bool| {
        let s = pick(ls, "o CONTRATADO", "a CONTRATADA", "o(a) CONTRATADO(A)");
        if cap {
            capitalize(&s)
        } else {
            s
        }
    };
    let pelo_contratado = pick(
        ls,
        "pelo CONTRATADO",
        "pela CONTRATADA",
        "pelo(a) CONTRATADO(A)",
    );
    let pelo_contratante = pick(
        cs,
        "pelo CONTRATANTE",
        "pela CONTRATANTE",
        "pelo(a) CONTRATANTE",
    );
    let ao_contratado = pick(ls, "ao CONTRATADO", "à CONTRATADA", "ao(à) CONTRATADO(A)");
    let ao_contratante = pick(cs, "ao CONTRATANTE", "à CONTRATANTE", "ao(à) CONTRATANTE");
    let do_contratado = pick(ls, "do CONTRATADO", "da CONTRATADA", "do(a) CONTRATADO(A)");
    let do_contratante = pick(cs, "do CONTRATANTE", "da CONTRATANTE", "do(a) CONTRATANTE");
    let label_contratado = pick(ls, "CONTRATADO", "CONTRATADA", "CONTRATADO(A)");
    let informado = pick(cs, "informado", "informada", "informado(a)");
    let convocado = pick(cs, "convocado", "convocada", "convocado(a)");
    let p = &a.price;

    let mut t = String::from("CONTRATO DE PRESTAÇÃO DE SERVIÇOS ADVOCATÍCIOS E DE HONORÁRIOS\n\n");
    t.push_str(&format!(
        "CONTRATANTE: {}\n\n",
        a.client_qualification.trim()
    ));
    t.push_str(&format!(
        "{label_contratado}: {}\n\n",
        a.lawyer_qualification.trim()
    ));
    t.push_str(
        "As partes acima qualificadas celebram o presente contrato de prestação de serviços \
         advocatícios, que se regerá pelas cláusulas e condições seguintes, pela Lei n.º 8.906/1994 \
         (Estatuto da Advocacia e da OAB), pelo Código de Ética e Disciplina da OAB e, no que \
         couber, pelo Código Civil.\n\n",
    );

    // 1 — objeto (sem texto próprio e com processo: representação no processo indicado)
    let object = match a.object.map(str::trim).filter(|o| !o.is_empty()) {
        Some(o) => o.trim_end_matches('.').to_string(),
        None if a.case.as_ref().is_some_and(|c| c.judicial) => format!(
            "representação e defesa dos interesses {do_contratante} na ação judicial indicada \
             nesta cláusula, em todos os seus termos"
        ),
        None if a.case.is_some() => format!(
            "assessoria e representação {do_contratante} no procedimento indicado nesta cláusula"
        ),
        None => a.fallback_object.trim().trim_end_matches('.').to_string(),
    };
    // 1 — objeto
    t.push_str("CLÁUSULA 1ª — DO OBJETO\n\n");
    t.push_str(&format!(
        "O presente contrato tem por objeto a prestação, {pelo_contratado} {ao_contratante}, de \
         serviços profissionais de advocacia consistentes em: {}.",
        object
    ));
    if let Some(c) = &a.case {
        let mut refs = Vec::new();
        if let Some(n) = c.number.filter(|n| !n.trim().is_empty()) {
            refs.push(if c.judicial {
                format!("ao processo n.º {n}")
            } else {
                format!("ao procedimento n.º {n}")
            });
        } else if c.judicial {
            refs.push("à ação judicial correspondente".into());
        } else {
            refs.push("ao procedimento extrajudicial correspondente".into());
        }
        if let Some(court) = c.court.filter(|s| !s.trim().is_empty()) {
            refs.push(if c.judicial {
                format!("em trâmite perante {}", court.trim())
            } else {
                format!("perante {}", court.trim())
            });
        }
        if let Some(o) = c.opposing.filter(|s| !s.trim().is_empty()) {
            refs.push(format!("em face de {}", o.trim()));
        }
        t.push_str(&format!(" Os serviços referem-se {}.", refs.join(", ")));
    }
    let judicial = a.case.as_ref().map(|c| c.judicial).unwrap_or(false);
    t.push_str("\n\nParágrafo primeiro. ");
    if judicial {
        t.push_str(
            "Estão compreendidos no objeto a elaboração das peças processuais, o acompanhamento \
             do processo, a participação em audiências e a interposição e o acompanhamento dos \
             recursos cabíveis perante o tribunal de segunda instância.",
        );
    } else {
        t.push_str(
            "Estão compreendidos no objeto a análise dos documentos, a elaboração das manifestações \
             e requerimentos necessários, as reuniões e o acompanhamento do procedimento até a sua \
             conclusão.",
        );
    }
    t.push_str(
        "\n\nParágrafo segundo. Não estão incluídos no objeto deste contrato, dependendo de ajuste \
         próprio de honorários: (a) recursos aos tribunais superiores; (b) ações autônomas, \
         incidentes e procedimentos conexos, ainda que decorrentes do objeto; (c) cumprimento de \
         sentença ou execução, quando não expressamente previstos acima; e (d) atuação que exija \
         deslocamento para outra comarca, salvo o reembolso das respectivas despesas.\n\n",
    );

    // 2 — obrigações do contratado
    t.push_str(&format!(
        "CLÁUSULA 2ª — DAS OBRIGAÇÕES {}\n\n",
        do_contratado.to_uppercase()
    ));
    t.push_str(&format!(
        "{} obriga-se a: (a) empregar zelo, diligência e a técnica jurídica adequada na defesa \
         dos interesses {do_contratante}; (b) manter {} {informado} sobre o andamento dos \
         serviços, sempre que solicitado; (c) guardar sigilo sobre as informações e os documentos \
         recebidos, nos termos do Estatuto da Advocacia; e (d) prestar contas dos valores \
         eventualmente recebidos em nome {do_contratante}.\n\n\
         Parágrafo único. A obrigação assumida é de meio, e não de resultado, não sendo possível \
         garantir o êxito da demanda.\n\n",
        contratado(true),
        contratante(false),
    ));

    // 3 — obrigações do contratante
    t.push_str(&format!(
        "CLÁUSULA 3ª — DAS OBRIGAÇÕES {}\n\n",
        do_contratante.to_uppercase()
    ));
    t.push_str(&format!(
        "{} obriga-se a: (a) fornecer, com veracidade e em tempo hábil, todas as informações e \
         os documentos necessários à execução dos serviços; (b) comparecer, quando {convocado}, a \
         audiências, perícias e reuniões; (c) comunicar imediatamente qualquer alteração de \
         endereço, telefone ou e-mail; (d) efetuar pontualmente os pagamentos ajustados; e (e) \
         arcar com as despesas previstas na Cláusula 7ª.\n\n",
        contratante(true)
    ));

    // 4 — honorários
    t.push_str("CLÁUSULA 4ª — DOS HONORÁRIOS\n\n");
    t.push_str(&format!(
        "Pelos serviços objeto deste contrato, {} pagará {ao_contratado} honorários advocatícios \
         no valor de {}.",
        contratante(false),
        brl_full(p.fee)
    ));
    let mut par = 1;
    let ord = |n: i32| match n {
        1 => "primeiro",
        2 => "segundo",
        3 => "terceiro",
        _ => "quarto",
    };
    if p.ibs_cbs > 0 || p.inss > 0 {
        let mut taxes = Vec::new();
        if p.ibs_cbs > 0 {
            taxes.push(format!(
                "IBS/CBS, à alíquota de {}, no valor de {}",
                percent(IBS_CBS_BP),
                format_brl(p.ibs_cbs)
            ));
        }
        if p.inss > 0 {
            taxes.push(format!(
                "contribuição previdenciária, à alíquota de {}, no valor de {}",
                percent(INSS_BP),
                format_brl(p.inss)
            ));
        }
        t.push_str(&format!(
            "\n\nParágrafo {}. Sobre os honorários incidem {}, valores que são acrescidos ao preço e \
             suportados {pelo_contratante}, que passa a totalizar {}.",
            ord(par),
            taxes.join(" e "),
            brl_full(p.base)
        ));
        par += 1;
    }
    t.push_str(&format!(
        "\n\nParágrafo {}. Os honorários de sucumbência eventualmente fixados pertencem \
         exclusivamente {ao_contratado}, nos termos dos arts. 22 e 23 da Lei n.º 8.906/1994, e não \
         se compensam nem se confundem com os honorários ora contratados.\n\n",
        ord(par)
    ));

    // 5 — pagamento
    t.push_str("CLÁUSULA 5ª — DA FORMA DE PAGAMENTO\n\n");
    let method = a
        .payment_method
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .map(|m| {
            let m = m.to_lowercase();
            format!(
                ", por meio de {}",
                if m == "pix" { "Pix".into() } else { m }
            )
        })
        .unwrap_or_default();
    if a.installments <= 1 {
        let when = a
            .parcels
            .first()
            .map(|(d, _)| format!(", em {}", d.format("%d/%m/%Y")))
            .unwrap_or_default();
        t.push_str(&format!(
            "O valor total de {} será pago à vista{when}{method}.",
            brl_full(p.total)
        ));
    } else {
        let n = a.installments;
        let each = a.parcels.first().map(|(_, v)| *v).unwrap_or(p.total / n);
        let uniform = a.parcels.iter().all(|(_, v)| *v == each);
        if p.interest > 0 {
            t.push_str(&format!(
                "O valor de {} será pago em {n} ({}) parcelas mensais e sucessivas, acrescido de \
                 juros remuneratórios simples de {} ao mês pelo prazo do parcelamento, no montante \
                 de {}, totalizando {}{method}",
                format_brl(p.base),
                number_words(n as u64)
                    .replace("um", "uma")
                    .replace("dois", "duas"),
                percent(a.interest_bp),
                format_brl(p.interest),
                brl_full(p.total)
            ));
        } else {
            t.push_str(&format!(
                "O valor total de {} será pago em {n} ({}) parcelas mensais e sucessivas, sem \
                 juros{method}",
                brl_full(p.total),
                number_words(n as u64)
                    .replace("um", "uma")
                    .replace("dois", "duas"),
            ));
        }
        if uniform {
            t.push_str(&format!(", de {} cada", format_brl(each)));
        }
        t.push_str(", com os seguintes vencimentos:\n");
        for (i, (d, v)) in a.parcels.iter().enumerate() {
            t.push_str(&format!(
                "\n{}ª parcela — {} — vencimento em {}",
                i + 1,
                format_brl(*v),
                d.format("%d/%m/%Y")
            ));
        }
        t.push('.');
    }
    t.push_str(&format!(
        "\n\nParágrafo único. A quitação de cada pagamento se dará pelo comprovante de pagamento ou \
         por recibo emitido {pelo_contratado}.\n\n"
    ));

    // 6 — mora
    t.push_str("CLÁUSULA 6ª — DA MORA E DO INADIMPLEMENTO\n\n");
    let mut charges = Vec::new();
    if a.late_fine_bp > 0 {
        charges.push(format!(
            "multa moratória de {} sobre o valor em atraso",
            percent(a.late_fine_bp)
        ));
    }
    if a.late_interest_bp > 0 {
        charges.push(format!(
            "juros de mora de {} ao mês, calculados pro rata die",
            percent(a.late_interest_bp)
        ));
    }
    let index = a.late_index.trim();
    if !index.is_empty() {
        charges.push(format!("correção monetária pelo {index}"));
    }
    if charges.is_empty() {
        t.push_str(&format!(
            "O atraso no pagamento de qualquer valor previsto neste contrato constitui {} em mora, \
             independentemente de notificação.",
            contratante(false)
        ));
    } else {
        let list = match charges.as_slice() {
            [one] => one.clone(),
            [rest @ .., last] if rest.iter().any(|x| x.contains(',')) => {
                format!("{}, e {last}", rest.join(", "))
            }
            [rest @ .., last] => format!("{} e {last}", rest.join(", ")),
            [] => String::new(),
        };
        t.push_str(&format!(
            "O atraso no pagamento de qualquer valor previsto neste contrato sujeitará {}, \
             independentemente de notificação, ao pagamento de {list}, desde a data do vencimento \
             até o efetivo pagamento.",
            contratante(false)
        ));
    }
    t.push_str(&format!(
        "\n\nParágrafo primeiro. O atraso superior a 30 (trinta) dias no pagamento de qualquer \
         parcela autoriza {} a considerar antecipadamente vencidas as parcelas vincendas, com os \
         acréscimos desta cláusula, sem prejuízo do ressarcimento das despesas de cobrança.\n\n\
         Parágrafo segundo. Este contrato, assinado pelas partes e por duas testemunhas, constitui \
         título executivo extrajudicial, nos termos do art. 24 da Lei n.º 8.906/1994 e do art. 784, \
         III, do Código de Processo Civil.\n\n",
        contratado(false)
    ));

    // 7 — despesas
    t.push_str("CLÁUSULA 7ª — DAS DESPESAS\n\n");
    t.push_str(&format!(
        "As custas processuais, taxas, emolumentos, honorários periciais e as despesas com \
         diligências, cópias, autenticações, correspondências e deslocamentos necessários à \
         execução deste contrato não estão incluídos nos honorários e serão suportados \
         {pelo_contratante}, mediante prévia comunicação ou reembolso comprovado.\n\n"
    ));

    // 8 — rescisão
    t.push_str("CLÁUSULA 8ª — DA RESCISÃO\n\n");
    t.push_str(&format!(
        "Este contrato poderá ser rescindido por qualquer das partes, mediante comunicação por \
         escrito.\n\n\
         Parágrafo primeiro. Em caso de revogação do mandato ou de rescisão sem justo motivo por \
         parte {do_contratante}, bem como de acordo, desistência ou transação realizados sem a \
         participação {do_contratado}, os honorários ajustados serão devidos integralmente, \
         vencendo-se antecipadamente as parcelas pendentes, sem prejuízo dos honorários de \
         sucumbência proporcionais ao trabalho realizado.\n\n\
         Parágrafo segundo. Em caso de renúncia ao mandato, {} fará jus aos honorários \
         proporcionais aos serviços já prestados e continuará a representar {} durante os 10 (dez) \
         dias seguintes à notificação, nos termos do art. 112 do Código de Processo Civil.\n\n",
        contratado(false),
        contratante(false)
    ));

    // 9 — vigência
    t.push_str("CLÁUSULA 9ª — DA VIGÊNCIA\n\n");
    t.push_str(
        "Este contrato vigora a partir da data de sua assinatura até a conclusão dos serviços \
         descritos na Cláusula 1ª, permanecendo exigíveis, após o seu término, as obrigações de \
         pagamento ainda pendentes.\n\n",
    );

    // 10 — LGPD
    t.push_str("CLÁUSULA 10ª — DA PROTEÇÃO DE DADOS PESSOAIS\n\n");
    t.push_str(&format!(
        "{} tratará os dados pessoais {do_contratante} exclusivamente para a execução deste \
         contrato, o exercício regular de direitos em processo judicial, administrativo ou arbitral \
         e o cumprimento de obrigações legais, nos termos da Lei n.º 13.709/2018 (LGPD), adotando \
         medidas de segurança adequadas e preservando o sigilo profissional.\n\n",
        contratado(true)
    ));

    // 11 — gerais
    t.push_str("CLÁUSULA 11ª — DAS DISPOSIÇÕES GERAIS\n\n");
    t.push_str(
        "A tolerância quanto ao descumprimento de qualquer cláusula não implicará novação nem \
         renúncia de direitos. Alterações deste contrato somente terão validade se feitas por \
         escrito. As partes reconhecem como válidas as comunicações feitas por e-mail ou aplicativo \
         de mensagens para os contatos indicados neste instrumento.\n\n",
    );

    // 12 — foro
    t.push_str("CLÁUSULA 12ª — DO FORO\n\n");
    let forum = a
        .forum
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .unwrap_or("____________________");
    t.push_str(&format!(
        "Fica eleito o foro da comarca de {forum} para dirimir quaisquer controvérsias oriundas \
         deste contrato, com renúncia a qualquer outro, por mais privilegiado que seja.\n\n"
    ));
    t.push_str(
        "E, por estarem justas e contratadas, as partes assinam o presente instrumento em 2 (duas) \
         vias de igual teor e forma, na presença das testemunhas abaixo.\n\n",
    );
    t.push_str(a.place_date);
    t.push_str("\n\n\n");
    t.push_str(&signature_line(
        a.client_name,
        if a.client_kind == "PJ" {
            a.client_signer
        } else {
            None
        },
        "CONTRATANTE",
    ));
    t.push_str("\n\n\n");
    t.push_str(&signature_line(a.lawyer_name, None, &label_contratado));
    t.push_str(
        "\n\n\nTESTEMUNHAS:\n\n\
         1. ______________________________\nNome:\nCPF:\n\n\
         2. ______________________________\nNome:\nCPF:",
    );
    t
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn prices() {
        // tributos sobre os honorários, somados
        let p = price(1_000_000, true, true, 1, 0);
        assert_eq!(
            (p.ibs_cbs, p.inss, p.base, p.total),
            (73_500, 110_000, 1_183_500, 1_183_500)
        );
        // juros simples de 1% a.m. pelo prazo: 12.000 em 12× = 13.440
        let p = price(1_200_000, false, false, 12, INSTALLMENT_INTEREST_BP);
        assert_eq!((p.interest, p.total), (144_000, 1_344_000));
        // sem juros / à vista não cobra juros
        assert_eq!(price(1_200_000, false, false, 12, 0).total, 1_200_000);
        assert_eq!(price(1_200_000, false, false, 1, 100).interest, 0);
        // arredondamento ao centavo
        assert_eq!(price(333, true, false, 1, 0).ibs_cbs, 24);
    }

    #[test]
    fn words() {
        assert_eq!(number_words(1), "um");
        assert_eq!(number_words(100), "cem");
        assert_eq!(number_words(101), "cento e um");
        assert_eq!(number_words(1_000), "mil");
        assert_eq!(number_words(1_050), "mil e cinquenta");
        assert_eq!(number_words(1_200), "mil e duzentos");
        assert_eq!(number_words(1_234), "mil duzentos e trinta e quatro");
        assert_eq!(number_words(11_835), "onze mil oitocentos e trinta e cinco");
        assert_eq!(number_words(2_500_000), "dois milhões e quinhentos mil");
        assert_eq!(number_words(1_000_001), "um milhão e um");
        assert_eq!(money_words(1_000_000), "dez mil reais");
        assert_eq!(money_words(100), "um real");
        assert_eq!(money_words(50), "cinquenta centavos");
        assert_eq!(
            money_words(1_183_535),
            "onze mil oitocentos e trinta e cinco reais e trinta e cinco centavos"
        );
        assert_eq!(money_words(100_000_000), "um milhão de reais");
        assert_eq!(brl_full(112_000), "R$ 1.120,00 (mil cento e vinte reais)");
        assert_eq!(percent(1000), "10% (dez por cento)");
        assert_eq!(percent(735), "7,35%");
        assert_eq!(percent(50), "0,5%");
    }

    fn agreement<'a>(
        parcels: &'a [(NaiveDate, i64)],
        p: Price,
        n: i64,
        interest: i64,
    ) -> Agreement<'a> {
        Agreement {
            client_kind: "PF",
            client_sex: Some("F"),
            client_name: "Maria Santos",
            client_qualification: "Maria Santos, brasileira, casada, professora.",
            client_signer: None,
            lawyer_sex: Some("M"),
            lawyer_name: "Rafael Lopes",
            lawyer_qualification: "Rafael Lopes, brasileiro, casado, inscrito na OAB n.º 123/SP.",
            object: Some("ajuizamento de ação revisional de contrato bancário."),
            fallback_object: "Honorários",
            case: Some(CaseRef {
                judicial: true,
                number: Some("1012345-64.2026.8.26.0100"),
                court: Some("TJSP — 3ª Vara Cível"),
                opposing: Some("Banco Alfa S.A."),
            }),
            price: p,
            installments: n,
            interest_bp: interest,
            parcels,
            payment_method: Some("Pix"),
            late_fine_bp: 1000,
            late_interest_bp: 100,
            late_index: "IPCA",
            forum: Some("São Paulo/SP"),
            place_date: "São Paulo/SP, 30 de dezembro de 2026.",
        }
    }

    #[test]
    fn full_text() {
        let p = price(1_200_000, true, true, 3, 100);
        let parcels: Vec<_> = crate::domain::finance::split_installments(p.total, 3)
            .into_iter()
            .zip(["2027-01-10", "2027-02-10", "2027-03-10"])
            .map(|(v, s)| (d(s), v))
            .collect();
        let t = fee_agreement(&agreement(&parcels, p, 3, 100));
        assert!(t.starts_with("CONTRATO DE PRESTAÇÃO DE SERVIÇOS ADVOCATÍCIOS"));
        assert!(t.contains("CONTRATANTE: Maria Santos, brasileira"));
        assert!(t.contains("CONTRATADO: Rafael Lopes"));
        assert!(t.contains("Os serviços referem-se ao processo n.º 1012345-64.2026.8.26.0100, em trâmite perante TJSP — 3ª Vara Cível, em face de Banco Alfa S.A."));
        assert!(t.contains("honorários advocatícios no valor de R$ 12.000,00 (doze mil reais)"));
        assert!(t.contains("IBS/CBS, à alíquota de 7,35%, no valor de R$ 882,00 e contribuição previdenciária, à alíquota de 11% (onze por cento), no valor de R$ 1.320,00"));
        assert!(
            t.contains("que passa a totalizar R$ 14.202,00 (quatorze mil duzentos e dois reais)")
        );
        assert!(t.contains("em 3 (três) parcelas mensais"));
        assert!(t.contains("juros remuneratórios simples de 1% (um por cento) ao mês"));
        assert!(t.contains("no montante de R$ 426,06, totalizando R$ 14.628,06"));
        assert!(t.contains("1ª parcela — R$ 4.876,02 — vencimento em 10/01/2027"));
        assert!(t.contains("multa moratória de 10% (dez por cento) sobre o valor em atraso, juros de mora de 1% (um por cento) ao mês, calculados pro rata die, e correção monetária pelo IPCA"));
        assert!(t.contains("foro da comarca de São Paulo/SP"));
        assert!(t.contains("a CONTRATANTE obriga-se") || t.contains("A CONTRATANTE obriga-se"));
        assert!(t.ends_with("2. ______________________________\nNome:\nCPF:"));
        assert!(!t.contains("(a)CONTR"));
    }

    #[test]
    fn cash_without_taxes() {
        let p = price(500_000, false, false, 1, 0);
        let parcels = [(d("2027-01-05"), 500_000)];
        let mut a = agreement(&parcels, p, 1, 0);
        a.late_index = "";
        a.late_fine_bp = 200;
        a.case = None;
        let t = fee_agreement(&a);
        assert!(t.contains("O valor total de R$ 5.000,00 (cinco mil reais) será pago à vista, em 05/01/2027, por meio de Pix."));
        assert!(!t.contains("IBS/CBS"));
        assert!(t.contains("Parágrafo primeiro. Os honorários de sucumbência"));
        assert!(t.contains(
            "multa moratória de 2% (dois por cento) sobre o valor em atraso e juros de mora"
        ));
        assert!(!t.contains("correção monetária"));
        assert!(
            t.contains("análise dos documentos"),
            "extrajudicial/sem processo"
        );
        assert!(t.contains("prestação, pelo CONTRATADO à CONTRATANTE, de"));
        assert!(t.contains("suportados pela CONTRATANTE, mediante"));
        a.object = None;
        let t = fee_agreement(&a);
        assert!(t.contains("consistentes em: Honorários."));
        a.case = Some(CaseRef {
            judicial: true,
            number: None,
            court: None,
            opposing: None,
        });
        let t = fee_agreement(&a);
        assert!(t.contains("consistentes em: representação e defesa dos interesses da CONTRATANTE na ação judicial indicada nesta cláusula, em todos os seus termos. Os serviços referem-se à ação judicial correspondente."));
    }
}

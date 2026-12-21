//! Cálculo de saldos ("partidas simples com contas"): cada lançamento
//! pertence a uma conta e tem direção entrada/saída.
//! Saldo realizado considera só `Pago`/`Recebido`; o previsto inclui `Previsto`.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxStatus {
    Previsto,
    Pago,
    Recebido,
}

impl TxStatus {
    pub fn is_settled(self) -> bool {
        !matches!(self, TxStatus::Previsto)
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Previsto" => Some(Self::Previsto),
            "Pago" => Some(Self::Pago),
            "Recebido" => Some(Self::Recebido),
            _ => None,
        }
    }

    /// Status "realizado" coerente com a direção: entrada → Recebido, saída → Pago.
    pub fn settled_for(d: Direction) -> Self {
        match d {
            Direction::In => Self::Recebido,
            Direction::Out => Self::Pago,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Previsto => "Previsto",
            Self::Pago => "Pago",
            Self::Recebido => "Recebido",
        }
    }
}

impl Direction {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "in" => Some(Self::In),
            "out" => Some(Self::Out),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::In => "in",
            Self::Out => "out",
        }
    }
}

/// Recebido só vale para entradas e Pago só para saídas.
pub fn status_fits(direction: Direction, status: TxStatus) -> bool {
    !matches!(
        (direction, status),
        (Direction::In, TxStatus::Pago) | (Direction::Out, TxStatus::Recebido)
    )
}

/// Primeiro e último dia do mês em ISO (`YYYY-MM-DD`). `None` para mês inválido.
pub fn month_bounds(year: i32, month: u32) -> Option<(String, String)> {
    use chrono::NaiveDate;
    let first = NaiveDate::from_ymd_opt(year, month, 1)?;
    let next = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)?
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)?
    };
    let last = next.pred_opt()?;
    Some((
        first.format("%Y-%m-%d").to_string(),
        last.format("%Y-%m-%d").to_string(),
    ))
}

#[derive(Debug, Clone, Copy)]
pub struct TxLine {
    pub direction: Direction,
    pub amount_cents: i64,
    pub status: TxStatus,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Balance {
    /// Saldo efetivo: abertura + recebidos − pagos.
    pub current: i64,
    /// Saldo projetado: inclui lançamentos previstos.
    pub projected: i64,
    pub income_settled: i64,
    pub expense_settled: i64,
    pub income_pending: i64,
    pub expense_pending: i64,
}

pub fn compute_balance(opening: i64, lines: &[TxLine]) -> Balance {
    let mut b = Balance::default();
    for l in lines {
        let amt = l.amount_cents.abs();
        match (l.direction, l.status.is_settled()) {
            (Direction::In, true) => b.income_settled += amt,
            (Direction::Out, true) => b.expense_settled += amt,
            (Direction::In, false) => b.income_pending += amt,
            (Direction::Out, false) => b.expense_pending += amt,
        }
    }
    b.current = opening + b.income_settled - b.expense_settled;
    b.projected = b.current + b.income_pending - b.expense_pending;
    b
}

/// Divide `total` centavos em `n` parcelas iguais; os centavos que sobram vão para a última.
/// `split_installments(100_000, 3)` → `[33_333, 33_333, 33_334]`.
pub fn split_installments(total: i64, n: i64) -> Vec<i64> {
    if n <= 0 || total <= 0 {
        return Vec::new();
    }
    let base = total / n;
    let mut v = vec![base; n as usize];
    if let Some(last) = v.last_mut() {
        *last += total - base * n;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tx(direction: Direction, amount_cents: i64, status: TxStatus) -> TxLine {
        TxLine {
            direction,
            amount_cents,
            status,
        }
    }

    #[test]
    fn empty_account_is_opening_balance() {
        let b = compute_balance(10_000, &[]);
        assert_eq!(b.current, 10_000);
        assert_eq!(b.projected, 10_000);
    }

    #[test]
    fn settled_and_pending_are_separated() {
        let lines = [
            tx(Direction::In, 500_000, TxStatus::Recebido), // honorários recebidos
            tx(Direction::Out, 120_000, TxStatus::Pago),    // aluguel pago
            tx(Direction::In, 300_000, TxStatus::Previsto), // honorário a receber
            tx(Direction::Out, 45_050, TxStatus::Previsto), // custas a pagar
        ];
        let b = compute_balance(100_000, &lines);
        assert_eq!(b.income_settled, 500_000);
        assert_eq!(b.expense_settled, 120_000);
        assert_eq!(b.current, 480_000);
        assert_eq!(b.projected, 480_000 + 300_000 - 45_050);
    }

    #[test]
    fn status_and_direction_rules() {
        assert!(status_fits(Direction::In, TxStatus::Recebido));
        assert!(status_fits(Direction::Out, TxStatus::Previsto));
        assert!(!status_fits(Direction::In, TxStatus::Pago));
        assert!(!status_fits(Direction::Out, TxStatus::Recebido));
        assert_eq!(TxStatus::settled_for(Direction::Out), TxStatus::Pago);
        assert_eq!(TxStatus::parse("Recebido"), Some(TxStatus::Recebido));
        assert_eq!(Direction::parse("x"), None);
    }

    #[test]
    fn month_ranges() {
        assert_eq!(
            month_bounds(2024, 2),
            Some(("2024-02-01".into(), "2024-02-29".into()))
        );
        assert_eq!(
            month_bounds(2026, 12),
            Some(("2026-12-01".into(), "2026-12-31".into()))
        );
        assert_eq!(month_bounds(2026, 13), None);
    }

    #[test]
    fn can_go_negative() {
        let b = compute_balance(0, &[tx(Direction::Out, 1, TxStatus::Pago)]);
        assert_eq!(b.current, -1);
    }

    #[test]
    fn installments_add_up() {
        assert_eq!(split_installments(100_000, 3), vec![33_333, 33_333, 33_334]);
        assert_eq!(split_installments(500, 1), vec![500]);
        assert_eq!(split_installments(5, 3), vec![1, 1, 3]);
        assert!(split_installments(100, 0).is_empty());
        for (t, n) in [(1_234_567, 7), (999, 12), (1, 1)] {
            assert_eq!(split_installments(t, n).iter().sum::<i64>(), t);
        }
    }
}

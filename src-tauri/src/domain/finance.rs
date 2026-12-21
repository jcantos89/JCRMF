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
    fn can_go_negative() {
        let b = compute_balance(0, &[tx(Direction::Out, 1, TxStatus::Pago)]);
        assert_eq!(b.current, -1);
    }
}

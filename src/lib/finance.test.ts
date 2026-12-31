import { describe, expect, it } from "vitest";
import {
  addMonths, currentPeriod, installmentLabel, isOverdue, lastDay, monthlyDueDates, periodLabel, periodRange, settledStatus,
  shiftPeriod, signed, splitInstallments, contractPrice,
} from "./finance";

describe("financeiro", () => {
  it("calcula o intervalo do período", () => {
    expect(periodRange({ scope: "mes", year: 2028, month: 2 })).toEqual({ date_from: "2028-02-01", date_to: "2028-02-29" });
    expect(periodRange({ scope: "mes", year: 2026, month: 12 })).toEqual({ date_from: "2026-12-01", date_to: "2026-12-31" });
    expect(periodRange({ scope: "ano", year: 2026, month: 5 })).toEqual({ date_from: "2026-01-01", date_to: "2026-12-31" });
    expect(periodRange({ scope: "tudo", year: 2026, month: 5 })).toEqual({ date_from: null, date_to: null });
    expect(lastDay(2027, 2)).toBe(28);
  });

  it("navega entre meses e anos", () => {
    const dez = currentPeriod("2026-12-21");
    expect(dez).toEqual({ scope: "mes", year: 2026, month: 12 });
    expect(shiftPeriod(dez, 1)).toEqual({ scope: "mes", year: 2027, month: 1 });
    expect(shiftPeriod({ scope: "mes", year: 2027, month: 1 }, -1)).toEqual(dez);
    expect(shiftPeriod({ scope: "mes", year: 2026, month: 3 }, -14)).toEqual({ scope: "mes", year: 2025, month: 1 });
    expect(shiftPeriod({ scope: "ano", year: 2026, month: 3 }, -1).year).toBe(2025);
  });

  it("rotula o período em pt-BR", () => {
    expect(periodLabel({ scope: "mes", year: 2026, month: 3 })).toBe("Março de 2026");
    expect(periodLabel({ scope: "ano", year: 2026, month: 3 })).toBe("2026");
    expect(periodLabel({ scope: "tudo", year: 2026, month: 3 })).toBe("Todo o período");
  });

  it("status, atraso e sinal", () => {
    expect(settledStatus("in")).toBe("Recebido");
    expect(settledStatus("out")).toBe("Pago");
    expect(isOverdue({ status: "Previsto", date: "2026-12-20" }, "2026-12-21")).toBe(true);
    expect(isOverdue({ status: "Previsto", date: "2026-12-21" }, "2026-12-21")).toBe(false);
    expect(isOverdue({ status: "Pago", date: "2026-01-01" }, "2026-12-21")).toBe(false);
    expect(signed({ direction: "out", amount_cents: 500 })).toBe(-500);
  });
});

describe("parcelas", () => {
  it("soma meses respeitando o fim do mês", () => {
    expect(addMonths("2026-01-31", 1)).toBe("2026-02-28");
    expect(addMonths("2028-01-31", 1)).toBe("2028-02-29");
    expect(addMonths("2026-11-15", 3)).toBe("2027-02-15");
    expect(monthlyDueDates("2026-12-10", 3)).toEqual(["2026-12-10", "2027-01-10", "2027-02-10"]);
    expect(monthlyDueDates("2026-12-10", 0)).toEqual([]);
  });
  it("divide o total sem perder centavos", () => {
    expect(splitInstallments(100_000, 3)).toEqual([33_333, 33_333, 33_334]);
    expect(splitInstallments(500, 1)).toEqual([500]);
    expect(splitInstallments(100, 0)).toEqual([]);
    expect(splitInstallments(1_234_567, 7).reduce((a, b) => a + b, 0)).toBe(1_234_567);
  });
  it("rótulo da parcela", () => {
    expect(installmentLabel({ contract_id: null, installment_no: null, installments: null })).toBeNull();
    expect(installmentLabel({ contract_id: 1, installment_no: 1, installments: 1 })).toBe("À vista");
    expect(installmentLabel({ contract_id: 1, installment_no: 2, installments: 5 })).toBe("Parcela 2/5");
  });
});

describe("contractPrice", () => {
  it("soma tributos e juros simples como o núcleo", () => {
    expect(contractPrice(1_000_000, true, true, 1, 0)).toEqual({
      fee: 1_000_000, ibs_cbs: 73_500, inss: 110_000, base: 1_183_500, interest: 0, total: 1_183_500,
    });
    expect(contractPrice(1_200_000, false, false, 12, 100).total).toBe(1_344_000);
    expect(contractPrice(1_200_000, true, true, 3, 100).total).toBe(1_462_806);
    expect(contractPrice(333, true, false, 1, 0).ibs_cbs).toBe(24);
  });
});

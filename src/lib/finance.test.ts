import { describe, expect, it } from "vitest";
import { currentPeriod, isOverdue, lastDay, periodLabel, periodRange, settledStatus, shiftPeriod, signed } from "./finance";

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

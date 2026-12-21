import { describe, expect, it } from "vitest";
import { compactBRL, greeting, monthLong, monthShort, niceScale } from "./chart";

describe("gráfico", () => {
  it("escala redonda", () => {
    expect(niceScale(1_234_567)).toEqual({ top: 1_500_000, step: 500_000, ticks: [0, 500_000, 1_000_000, 1_500_000] });
    expect(niceScale(800_000).ticks).toEqual([0, 200_000, 400_000, 600_000, 800_000]);
    expect(niceScale(0)).toEqual({ top: 1, step: 1, ticks: [0, 1] });
    const s = niceScale(37);
    expect(s.top).toBeGreaterThanOrEqual(37);
  });

  it("valores compactos em reais", () => {
    expect(compactBRL(85_000)).toBe("R$ 850");
    expect(compactBRL(1_200_000)).toBe("R$ 12 mil");
    expect(compactBRL(1_250_000)).toBe("R$ 12,5 mil");
    expect(compactBRL(120_000_000)).toBe("R$ 1,2 mi");
    expect(compactBRL(-500_000)).toBe("-R$ 5 mil");
    expect(compactBRL(0)).toBe("R$ 0");
  });

  it("meses e saudação", () => {
    expect(monthShort("2026-03")).toBe("mar");
    expect(monthShort("2027-01", true)).toBe("jan/27");
    expect(monthLong("2026-12")).toBe("Dezembro de 2026");
    expect(greeting(8)).toBe("Bom dia");
    expect(greeting(14)).toBe("Boa tarde");
    expect(greeting(21)).toBe("Boa noite");
    expect(greeting(2)).toBe("Boa noite");
  });
});

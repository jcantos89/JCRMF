import { describe, expect, it } from "vitest";
import {
  centsFromDigits, daysBetween, formatAmountInput, formatBRL, formatDate, maskDateBR, parseBRL, parseDateBR,
  relativeDays, todayISO,
} from "./format";

describe("formatBRL", () => {
  it("formata centavos em reais", () => {
    expect(formatBRL(0)).toBe("R$ 0,00");
    expect(formatBRL(5)).toBe("R$ 0,05");
    expect(formatBRL(123456)).toBe("R$ 1.234,56");
    expect(formatBRL(100000000)).toBe("R$ 1.000.000,00");
    expect(formatBRL(-123456)).toBe("-R$ 1.234,56");
  });
});

describe("parseBRL", () => {
  it("aceita formatos pt-BR", () => {
    expect(parseBRL("1.234,56")).toBe(123456);
    expect(parseBRL("R$ 1.234,56")).toBe(123456);
    expect(parseBRL("10")).toBe(1000);
    expect(parseBRL("0,5")).toBe(50);
    expect(parseBRL("-3,20")).toBe(-320);
  });
  it("rejeita entradas inválidas", () => {
    expect(() => parseBRL("")).toThrow();
    expect(() => parseBRL("1,234")).toThrow();
    expect(() => parseBRL("abc")).toThrow();
  });
  it("ida e volta", () => {
    for (const v of [0, 1, 99, 100, 123456, 987654321]) expect(parseBRL(formatBRL(v))).toBe(v);
  });
});

describe("datas", () => {
  it("ISO ↔ DD/MM/AAAA", () => {
    expect(formatDate("2024-03-07")).toBe("07/03/2024");
    expect(formatDate("2024-03-07T10:20:00")).toBe("07/03/2024");
    expect(formatDate(null)).toBe("");
    expect(parseDateBR("07/03/2024")).toBe("2024-03-07");
    expect(parseDateBR("31/02/2024")).toBeNull();
    expect(parseDateBR("7/3/2024")).toBeNull();
  });
  it("hoje usa data local", () => {
    expect(todayISO(new Date(2026, 0, 5, 23, 59))).toBe("2026-01-05");
  });
});

describe("entradas", () => {
  it("máscara de data", () => {
    expect(maskDateBR("0")).toBe("0");
    expect(maskDateBR("0703")).toBe("07/03");
    expect(maskDateBR("07032024999")).toBe("07/03/2024");
  });
  it("valor por dígitos", () => {
    expect(centsFromDigits("")).toBeNull();
    expect(centsFromDigits("000")).toBeNull();
    expect(centsFromDigits("1.234,56")).toBe(123456);
    expect(formatAmountInput(123456)).toBe("1.234,56");
    expect(formatAmountInput(null)).toBe("");
  });
  it("datas relativas", () => {
    expect(daysBetween("2024-02-28", "2024-03-01")).toBe(2);
    expect(relativeDays("2026-12-21", "2026-12-21")).toBe("hoje");
    expect(relativeDays("2026-12-20", "2026-12-21")).toBe("ontem");
    expect(relativeDays("2026-12-11", "2026-12-21")).toBe("há 10 dias");
    expect(relativeDays("2026-06-21", "2026-12-21")).toBe("há 6 meses");
    expect(relativeDays("2026-12-24", "2026-12-21")).toBe("em 3 dias");
  });
});

describe("data/hora e tamanhos", () => {
  it("formata", async () => {
    const { formatDateTime, formatBytes } = await import("./format");
    expect(formatDateTime("2026-12-21T14:03:09")).toBe("21/12/2026 às 14:03");
    expect(formatDateTime("2026-12-21")).toBe("21/12/2026");
    expect(formatDateTime(null)).toBe("");
    expect(formatBytes(850)).toBe("850 bytes");
    expect(formatBytes(12_300)).toBe("12 KB");
    expect(formatBytes(3_565_158)).toBe("3,4 MB");
  });
});

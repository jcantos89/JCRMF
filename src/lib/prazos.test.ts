import { describe, expect, it } from "vitest";
import { businessDaysLeft, deadlineFrom, easter, holidays, isBusinessDay, suggestPriority } from "./prazos";

const d = (s: string) => {
  const [y, m, day] = s.split("-").map(Number);
  return new Date(y, m - 1, day);
};

describe("prazos", () => {
  it("calcula a Páscoa e os feriados móveis", () => {
    expect(easter(2026).toDateString()).toBe(d("2026-04-05").toDateString());
    expect(easter(2027).toDateString()).toBe(d("2027-03-28").toDateString());
    const h = holidays(2027);
    expect(h.has("2027-02-08")).toBe(true); // Carnaval segunda
    expect(h.has("2027-02-09")).toBe(true); // Carnaval terça
    expect(h.has("2027-03-26")).toBe(true); // Sexta-feira Santa
    expect(h.has("2027-05-27")).toBe(true); // Corpus Christi
    expect(holidays(2026).has("2026-06-04")).toBe(true);
    expect(h.has("2027-11-20")).toBe(true); // Consciência Negra
  });

  it("dia útil exclui fim de semana, feriado e recesso", () => {
    expect(isBusinessDay(d("2026-03-02"))).toBe(true);
    expect(isBusinessDay(d("2026-03-07"))).toBe(false);
    expect(isBusinessDay(d("2026-04-21"))).toBe(false);
    expect(isBusinessDay(d("2026-12-21"))).toBe(false);
    expect(isBusinessDay(d("2027-01-20"))).toBe(false);
    expect(isBusinessDay(d("2027-01-21"))).toBe(true);
  });

  it("conta o prazo a partir da disponibilização", () => {
    expect(deadlineFrom("2026-03-02", 15)).toEqual({
      published: "2026-03-03", start: "2026-03-04", due: "2026-03-24",
    });
    // sexta-feira: publica na segunda, começa na terça
    expect(deadlineFrom("2026-03-06", 5)).toEqual({
      published: "2026-03-09", start: "2026-03-10", due: "2026-03-16",
    });
    // Sexta-feira Santa no meio
    expect(deadlineFrom("2026-04-02", 5).due).toBe("2026-04-13");
    // recesso forense
    expect(deadlineFrom("2026-12-18", 5)).toEqual({
      published: "2027-01-21", start: "2027-01-22", due: "2027-01-28",
    });
    expect(deadlineFrom("2026-03-02", 1).due).toBe("2026-03-04");
  });

  it("conta dias úteis restantes e sugere urgência", () => {
    expect(businessDaysLeft("2026-03-02", "2026-03-02")).toBe(0);
    expect(businessDaysLeft("2026-03-02", "2026-03-06")).toBe(4);
    expect(businessDaysLeft("2026-03-06", "2026-03-09")).toBe(1);
    expect(businessDaysLeft("2026-03-09", "2026-03-06")).toBe(-1);
    expect(suggestPriority(-1)).toBe("Urgente");
    expect(suggestPriority(2)).toBe("Urgente");
    expect(suggestPriority(5)).toBe("Alta");
    expect(suggestPriority(10)).toBe("Média");
    expect(suggestPriority(11)).toBe("Baixa");
  });
});

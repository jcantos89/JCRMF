import { describe, expect, it } from "vitest";
import { bucketOf, dueLabel, groupTasks, maskTime, nextStatus, normalizeTime, reminderShort } from "./tasks";

const today = "2026-12-21"; // segunda-feira

describe("tarefas", () => {
  it("classifica por prazo", () => {
    expect(bucketOf({ due_date: "2026-12-20", status: "Pendente" }, today)).toBe("atrasadas");
    expect(bucketOf({ due_date: today, status: "Pendente" }, today)).toBe("hoje");
    expect(bucketOf({ due_date: "2026-12-28", status: "Pendente" }, today)).toBe("semana");
    expect(bucketOf({ due_date: "2026-12-29", status: "Pendente" }, today)).toBe("depois");
    expect(bucketOf({ due_date: null, status: "Em andamento" }, today)).toBe("sem_prazo");
    expect(bucketOf({ due_date: "2026-12-01", status: "Concluída" }, today)).toBe("concluidas");
  });

  it("agrupa na ordem certa e omite grupos vazios", () => {
    const g = groupTasks(
      [
        { id: 1, due_date: null, status: "Pendente" },
        { id: 2, due_date: "2026-12-01", status: "Pendente" },
        { id: 3, due_date: today, status: "Pendente" },
      ],
      today,
    );
    expect(g.map((x) => x.bucket)).toEqual(["atrasadas", "hoje", "sem_prazo"]);
  });

  it("rótulos de prazo", () => {
    expect(dueLabel(today, "Pendente", today)).toBe("Hoje");
    expect(dueLabel("2026-12-22", "Pendente", today)).toBe("Amanhã");
    expect(dueLabel("2026-12-20", "Pendente", today)).toBe("Atrasada · ontem");
    expect(dueLabel("2026-12-16", "Pendente", today)).toBe("Atrasada há 5 dias");
    expect(dueLabel("2026-12-24", "Pendente", today)).toMatch(/^qui, 24\/12$/);
    expect(dueLabel("2027-01-15", "Pendente", today)).toBe("15/01/2027");
    expect(dueLabel(null, "Pendente", today)).toBe("Sem prazo");
  });

  it("ciclo de status", () => {
    expect(nextStatus("Pendente")).toBe("Em andamento");
    expect(nextStatus("Em andamento")).toBe("Concluída");
    expect(nextStatus("Concluída")).toBe("Pendente");
  });
});

describe("lembretes e hora", () => {
  it("rótulos curtos", () => {
    expect([5, 60, 300, 1440, 10080].map(reminderShort)).toEqual(["5 min", "1 h", "5 h", "1 dia", "1 semana"]);
  });
  it("normaliza a hora", () => {
    expect(normalizeTime("9:30")).toBe("09:30");
    expect(normalizeTime("0930")).toBe("09:30");
    expect(normalizeTime(" 14:05 ")).toBe("14:05");
    expect(normalizeTime("")).toBe("");
    expect(normalizeTime("24:00")).toBeNull();
    expect(normalizeTime("12:60")).toBeNull();
    expect(normalizeTime("abc")).toBeNull();
  });
  it("máscara", () => {
    expect(maskTime("0930")).toBe("09:30");
    expect(maskTime("14")).toBe("14");
    expect(maskTime("14:3x5")).toBe("14:35");
  });
});

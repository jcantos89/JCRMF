import { describe, expect, it } from "vitest";
import { formatCaseNumber } from "./documents";
import { areaLabel, maritalLabel, nationalityLabel } from "./legal";

describe("qualificação (frontend)", () => {
  it("flexiona estado civil e nacionalidade pelo sexo", () => {
    expect(maritalLabel("casado", "F")).toBe("casada");
    expect(maritalLabel("viuvo", "M")).toBe("viúvo");
    expect(maritalLabel("uniao_estavel", "F")).toBe("em união estável");
    expect(maritalLabel("casado", null)).toBe("casado/casada");
    expect(maritalLabel(null, "F")).toBe("");
    expect(nationalityLabel("brasileiro", "F")).toBe("brasileira");
    expect(nationalityLabel("português", "F")).toBe("portuguesa");
    expect(nationalityLabel("alemão", "F")).toBe("alemã");
    expect(nationalityLabel("belga", "F")).toBe("belga");
    expect(nationalityLabel("japonês", "M")).toBe("japonês");
  });

  it("mostra siglas de área por extenso", () => {
    expect(areaLabel("JEFAZ")).toBe("JEFAZ — Juizado Especial da Fazenda Pública");
    expect(areaLabel("Ambiental")).toBe("Ambiental");
  });

  it("formata CNJ e preserva protocolo extrajudicial", () => {
    expect(formatCaseNumber("10123456520258260100")).toBe("1012345-65.2025.8.26.0100");
    expect(formatCaseNumber("SEI 23000.012345/2026-11")).toBe("SEI 23000.012345/2026-11");
    expect(formatCaseNumber("12345")).toBe("12345");
    expect(formatCaseNumber(null)).toBe("");
  });
});

import { describe, expect, it } from "vitest";
import {
  formatDoc, isValidCNJ, isValidCNPJ, isValidCPF, maskCEP, maskCNJ, maskCNPJ, maskCPF, maskDoc, maskPhone,
} from "./documents";

describe("CPF", () => {
  it("valida dígitos verificadores", () => {
    expect(isValidCPF("529.982.247-25")).toBe(true);
    expect(isValidCPF("11144477735")).toBe(true);
    expect(isValidCPF("529.982.247-24")).toBe(false);
    expect(isValidCPF("111.111.111-11")).toBe(false);
    expect(isValidCPF("")).toBe(false);
  });
  it("máscara progressiva", () => {
    expect(maskCPF("529")).toBe("529");
    expect(maskCPF("5299822")).toBe("529.982.2");
    expect(maskCPF("52998224725999")).toBe("529.982.247-25");
  });
});

describe("CNPJ", () => {
  it("numérico e alfanumérico", () => {
    expect(isValidCNPJ("11.222.333/0001-81")).toBe(true);
    expect(isValidCNPJ("00.000.000/0001-91")).toBe(true);
    expect(isValidCNPJ("12.ABC.345/01DE-35")).toBe(true);
    expect(isValidCNPJ("12abc34501de35")).toBe(true);
    expect(isValidCNPJ("11.222.333/0001-82")).toBe(false);
    expect(isValidCNPJ("00.000.000/0000-00")).toBe(false);
  });
  it("máscara", () => {
    expect(maskCNPJ("11222333000181")).toBe("11.222.333/0001-81");
    expect(maskCNPJ("12abc34501de35")).toBe("12.ABC.345/01DE-35");
  });
});

describe("CNJ", () => {
  it("máscara NNNNNNN-DD.AAAA.J.TR.OOOO", () => {
    expect(maskCNJ("00012345620248260100")).toBe("0001234-56.2024.8.26.0100");
    expect(maskCNJ("00012345")).toBe("0001234-5");
  });
  it("valida DV mod 97", () => {
    // DV de 0000001 2024 8 26 0100: 98 - (00000012024826010000 mod 97)
    const base = "0000001" + "2024826" + "0100" + "00";
    let r = 0;
    for (const c of base) r = (r * 10 + Number(c)) % 97;
    const dv = (98 - r).toString().padStart(2, "0");
    expect(isValidCNJ(`0000001-${dv}.2024.8.26.0100`)).toBe(true);
    expect(isValidCNJ(`0000001-${dv === "00" ? "01" : "00"}.2024.8.26.0100`)).toBe(false);
    expect(isValidCNJ("123")).toBe(false);
  });
});

describe("CEP", () => {
  it("máscara", () => expect(maskCEP("01310100")).toBe("01310-100"));
});

describe("telefone e documento", () => {
  it("máscara de telefone fixo e celular", () => {
    expect(maskPhone("1133334444")).toBe("(11) 3333-4444");
    expect(maskPhone("11987654321")).toBe("(11) 98765-4321");
    expect(maskPhone("119")).toBe("(11) 9");
  });
  it("formata documento pelo tamanho", () => {
    expect(formatDoc("52998224725")).toBe("529.982.247-25");
    expect(formatDoc("11222333000181")).toBe("11.222.333/0001-81");
    expect(formatDoc(null)).toBe("");
    expect(maskDoc("PJ", "12abc34501de35")).toBe("12.ABC.345/01DE-35");
  });
});

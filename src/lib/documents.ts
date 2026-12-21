// CPF / CNPJ / CNJ — validação e máscaras. Espelha `src-tauri/src/domain/`.
// O backend sempre revalida; isto é só para feedback imediato no formulário.

export const onlyDigits = (s: string) => s.replace(/\D/g, "");
/** Mantém [0-9A-Z] (CNPJ alfanumérico, vigente desde jul/2026). */
export const normalizeDoc = (s: string) => s.toUpperCase().replace(/[^0-9A-Z]/g, "");

export function isValidCPF(input: string): boolean {
  const s = normalizeDoc(input);
  if (!/^\d{11}$/.test(s) || /^(\d)\1{10}$/.test(s)) return false;
  const d = [...s].map(Number);
  const dv = (len: number) => {
    let sum = 0;
    for (let i = 0; i < len; i++) sum += d[i] * (len + 1 - i);
    const r = (sum * 10) % 11;
    return r === 10 ? 0 : r;
  };
  return dv(9) === d[9] && dv(10) === d[10];
}

export function isValidCNPJ(input: string): boolean {
  const s = normalizeDoc(input);
  if (!/^[0-9A-Z]{12}\d{2}$/.test(s)) return false;
  const v = [...s].map((c) => c.charCodeAt(0) - 48);
  if (v.every((x) => x === v[0])) return false;
  const w1 = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
  const w2 = [6, ...w1];
  const dv = (w: number[]) => {
    const r = w.reduce((acc, wi, i) => acc + wi * v[i], 0) % 11;
    return r < 2 ? 0 : 11 - r;
  };
  return dv(w1) === v[12] && dv(w2) === v[13];
}

function applyMask(value: string, pattern: string): string {
  let out = "";
  let i = 0;
  for (const p of pattern) {
    if (i >= value.length) break;
    if (p === "#") out += value[i++];
    else out += p;
  }
  return out;
}

export const maskCPF = (s: string) => applyMask(onlyDigits(s).slice(0, 11), "###.###.###-##");
export const maskCNPJ = (s: string) => applyMask(normalizeDoc(s).slice(0, 14), "##.###.###/####-##");
export const maskCEP = (s: string) => applyMask(onlyDigits(s).slice(0, 8), "#####-###");
export const maskCNJ = (s: string) => applyMask(onlyDigits(s).slice(0, 20), "#######-##.####.#.##.####");

function mod97(s: string): number {
  let acc = 0;
  for (const ch of s) acc = (acc * 10 + Number(ch)) % 97;
  return acc;
}

export function isValidCNJ(input: string): boolean {
  const d = onlyDigits(input);
  if (d.length !== 20) return false;
  const seq = d.slice(0, 7), dv = d.slice(7, 9), rest = d.slice(9);
  if (rest[4] === "0") return false; // segmento J
  const calc = 98 - mod97(seq + rest + "00");
  return calc.toString().padStart(2, "0") === dv;
}

/** (11) 98765-4321 ou (11) 3333-4444 conforme a quantidade de dígitos. */
export function maskPhone(s: string): string {
  const d = onlyDigits(s).slice(0, 11);
  return d.length <= 10 ? applyMask(d, "(##) ####-####") : applyMask(d, "(##) #####-####");
}

/** Máscara de documento conforme o tipo de pessoa. */
export const maskDoc = (kind: "PF" | "PJ", s: string) => (kind === "PF" ? maskCPF(s) : maskCNPJ(s));

/** Exibição de documento já gravado (só dígitos/letras) — escolhe pelo tamanho. */
export function formatDoc(s: string | null | undefined): string {
  if (!s) return "";
  const n = normalizeDoc(s);
  return n.length === 11 ? maskCPF(n) : n.length === 14 ? maskCNPJ(n) : n;
}

export const UFS = [
  "AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS", "MT", "PA", "PB", "PE", "PI", "PR",
  "RJ", "RN", "RO", "RR", "RS", "SC", "SE", "SP", "TO",
] as const;

/** Exibe o número do processo: CNJ (20 dígitos) com máscara; protocolo extrajudicial como foi digitado. */
export function formatCaseNumber(n: string | null | undefined): string {
  if (!n) return "";
  return /^\d{20}$/.test(n) ? maskCNJ(n) : n;
}

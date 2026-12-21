// Estado global de UI: paleta de comandos, painel lateral e eventos de atalho.
import type { Section } from "./router.svelte";

class Ui {
  paletteOpen = $state(false);
  /** Seção que pediu "novo registro" (Ctrl+N). As telas observam isto. */
  newRequest = $state<{ section: Section; n: number } | null>(null);
  quickTaskOpen = $state(false);
  firmName = $state("Meu Escritório");

  requestNew(section: Section) {
    this.newRequest = { section, n: (this.newRequest?.n ?? 0) + 1 };
  }
}

export const ui = new Ui();

/** Aplica a cor de destaque configurável nas variáveis CSS. */
export function applyAccent(hex: string) {
  if (!/^#[0-9a-fA-F]{6}$/.test(hex)) return;
  document.documentElement.style.setProperty("--accent", hex);
}

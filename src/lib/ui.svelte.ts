// Estado global de UI: paleta de comandos, painel lateral e eventos de atalho.
import type { Section } from "./router.svelte";

class Ui {
  paletteOpen = $state(false);
  /** Pedido de "novo registro" (Ctrl+N / paleta). A tela da seção consome (zera) ao abrir o painel. */
  newRequest = $state<{ section: Section; n: number } | null>(null);
  quickTaskOpen = $state(false);
  /** Contexto da tela atual para a tarefa rápida (ex.: na ficha de um processo, já vem vinculada). */
  taskContext = $state<{ case_id?: number | null; case_label?: string; client_id?: number | null; client_name?: string } | null>(null);
  /** Incrementado após gravações feitas fora da tela atual (ex.: tarefa rápida). Telas recarregam ao mudar. */
  dataVersion = $state(0);
  firmName = $state("Meu Escritório");

  dataChanged() {
    this.dataVersion++;
  }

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

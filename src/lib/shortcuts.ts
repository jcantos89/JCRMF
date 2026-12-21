// Atalhos globais. Ctrl e ⌘ são equivalentes.
import { api } from "./api";
import { router, SECTIONS } from "./router.svelte";
import { ui } from "./ui.svelte";

export function handleGlobalKeydown(e: KeyboardEvent) {
  const mod = e.ctrlKey || e.metaKey;
  const key = e.key.toLowerCase();

  if (mod && !e.shiftKey && key === "k") {
    e.preventDefault();
    ui.paletteOpen = !ui.paletteOpen;
    return;
  }
  if (mod && !e.shiftKey && key === "q") {
    // Encerra de verdade, mesmo com a bandeja ativa.
    e.preventDefault();
    api.quit().catch(() => {});
    return;
  }
  if (mod && e.shiftKey && key === "t") {
    e.preventDefault();
    ui.paletteOpen = false;
    ui.quickTaskOpen = true;
    return;
  }
  if (mod && !e.shiftKey && key === "n") {
    e.preventDefault();
    ui.paletteOpen = false;
    const target = router.section === "dashboard" || router.section === "configuracoes" || router.section === "andamentos" ? "clientes" : router.section;
    if (target === "tarefas") {
      ui.quickTaskOpen = true;
    } else {
      // Só navega se mudar de seção — numa ficha, o painel abre ali mesmo.
      if (router.section !== target) router.go(target);
      ui.requestNew(target);
    }
    return;
  }
  if (e.altKey && !mod && /^[1-7]$/.test(e.key)) {
    e.preventDefault();
    const s = SECTIONS[Number(e.key) - 1];
    if (s) router.go(s.id);
  }
}

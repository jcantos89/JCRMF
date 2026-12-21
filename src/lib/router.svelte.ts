// Roteador mínimo baseado em hash (#/clientes, #/clientes/12).
export type Section = "dashboard" | "clientes" | "processos" | "tarefas" | "financeiro" | "andamentos" | "configuracoes";

export const SECTIONS: { id: Section; label: string; icon: string; key: string }[] = [
  { id: "dashboard", label: "Dashboard", icon: "home", key: "1" },
  { id: "clientes", label: "Clientes", icon: "users", key: "2" },
  { id: "processos", label: "Processos", icon: "scale", key: "3" },
  { id: "tarefas", label: "Tarefas", icon: "check", key: "4" },
  { id: "financeiro", label: "Financeiro", icon: "wallet", key: "5" },
  { id: "andamentos", label: "Andamentos", icon: "news", key: "6" },
  { id: "configuracoes", label: "Configurações", icon: "gear", key: "7" },
];

function parse(hash: string): { section: Section; param: string | null } {
  const [, s, p] = hash.replace(/^#/, "").split("/");
  const section = (SECTIONS.find((x) => x.id === s)?.id ?? "dashboard") as Section;
  return { section, param: p ?? null };
}

class Router {
  section = $state<Section>("dashboard");
  param = $state<string | null>(null);

  constructor() {
    if (typeof window === "undefined") return;
    const sync = () => Object.assign(this, parse(location.hash));
    sync();
    window.addEventListener("hashchange", sync);
  }

  go(section: Section, param?: string | number) {
    location.hash = `/${section}${param != null ? `/${param}` : ""}`;
  }
}

export const router = new Router();

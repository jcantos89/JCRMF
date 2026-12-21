// Camada fina sobre `invoke`. Toda chamada ao backend passa por aqui.
import { invoke } from "@tauri-apps/api/core";

export interface AppError {
  code: string;
  message: string;
}

/** Converte qualquer erro em mensagem pt-BR exibível. */
export function errorMessage(e: unknown): string {
  if (e && typeof e === "object" && "message" in e) return String((e as AppError).message);
  if (typeof e === "string") return e;
  return "Ocorreu um erro inesperado.";
}

export interface AppInfo {
  version: string;
  schema_version: number;
  data_dir: string;
  db_file: string;
}

export type Settings = Record<string, string>;

export interface SearchHit {
  kind: "client" | "case";
  id: number;
  title: string;
  subtitle: string | null;
}

/** Fora do Tauri (ex.: `npm run dev` no navegador) os comandos não existem. */
export const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!inTauri) throw { code: "no_backend", message: "Backend indisponível (abra pelo aplicativo)." };
  return invoke<T>(cmd, args);
}

export const api = {
  appInfo: () => call<AppInfo>("app_info"),
  settings: {
    get: () => call<Settings>("settings_get"),
    set: (key: string, value: string) => call<void>("settings_set", { key, value }),
  },
  search: (query: string) => call<SearchHit[]>("global_search", { query }),
};

export type ToastKind = "success" | "error" | "info";
export interface Toast {
  id: number;
  kind: ToastKind;
  message: string;
}

let seq = 0;
export const toasts = $state<Toast[]>([]);

export function toast(message: string, kind: ToastKind = "success", ms = kind === "error" ? 6000 : 3000) {
  const id = ++seq;
  toasts.push({ id, kind, message });
  setTimeout(() => dismiss(id), ms);
}

export function dismiss(id: number) {
  const i = toasts.findIndex((t) => t.id === id);
  if (i >= 0) toasts.splice(i, 1);
}

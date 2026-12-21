// Confirmação de ações destrutivas — o único diálogo bloqueante do app.
export interface ConfirmRequest {
  title: string;
  message: string;
  confirmLabel: string;
  resolve: (ok: boolean) => void;
}

class ConfirmState {
  current = $state<ConfirmRequest | null>(null);
}
export const confirmState = new ConfirmState();

export function confirmDestructive(title: string, message: string, confirmLabel = "Excluir"): Promise<boolean> {
  return new Promise((resolve) => {
    confirmState.current?.resolve(false);
    confirmState.current = { title, message, confirmLabel, resolve };
  });
}

export function answer(ok: boolean) {
  const c = confirmState.current;
  confirmState.current = null;
  c?.resolve(ok);
}

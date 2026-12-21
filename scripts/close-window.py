#!/usr/bin/env python3
"""Fecha uma janela X11 como o usuário faria (WM_DELETE_WINDOW), sem matar o processo.

Uso: close-window.py <trecho do título>   (requer python3-xlib e DISPLAY)
Sai com 1 se nenhuma janela com esse título for encontrada.
"""
import sys

from Xlib import X, display, protocol


def walk(win):
    for child in win.query_tree().children:
        yield child
        yield from walk(child)


def main() -> int:
    title = sys.argv[1] if len(sys.argv) > 1 else "LawCRM"
    d = display.Display()
    wm_delete = d.intern_atom("WM_DELETE_WINDOW")
    wm_protocols = d.intern_atom("WM_PROTOCOLS")
    for win in walk(d.screen().root):
        try:
            name = win.get_wm_name()
        except Exception:  # janela sumiu no meio da varredura
            continue
        if name and title in str(name):
            ev = protocol.event.ClientMessage(
                window=win, client_type=wm_protocols, data=(32, [wm_delete, X.CurrentTime, 0, 0, 0])
            )
            win.send_event(ev)
            d.flush()
            print(f"WM_DELETE_WINDOW enviado para {hex(win.id)} ({name})")
            return 0
    print(f"nenhuma janela com '{title}' no título", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())

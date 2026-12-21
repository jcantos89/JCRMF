#!/usr/bin/env bash
# Teste de fumaça do AppImage num Arch Linux limpo (container), sem rede.
#
# Verifica: o AppImage monta via FUSE e abre a janela com o WebView; o banco é criado
# na pasta XDG do usuário; a bandeja funciona com a libayatana-appindicator que vem
# dentro do AppImage (fechar a janela só a esconde); SIGTERM (desligamento do sistema)
# encerra tudo limpo (código 0, sem processos restantes, WAL zerado, "encerrando" no log).
#
# Uso: scripts/smoke-appimage-arch.sh <LawCRM.AppImage> [pasta-de-saida]
# Requer: docker, python3-xlib, Xvfb (se não houver DISPLAY), ImageMagick (opcional, captura de tela).
set -euo pipefail

APPIMAGE=$(realpath "${1:?informe o caminho do .AppImage}")
OUT=$(realpath -m "${2:-smoke-out}")
HERE=$(cd "$(dirname "$0")" && pwd)
IMAGE=lawcrm-arch-smoke
NAME=lawcrm-smoke-$$
mkdir -p "$OUT"

log() { printf '\n==> %s\n' "$*"; }
fail() { printf '\nFALHOU: %s\n' "$*" >&2; docker logs "$NAME" >"$OUT/container.log" 2>&1 || true; exit 1; }

XVFB_PID=
cleanup() {
  docker rm -f "$NAME" >/dev/null 2>&1 || true
  [ -n "$XVFB_PID" ] && kill "$XVFB_PID" 2>/dev/null || true
}
trap cleanup EXIT

if [ -z "${DISPLAY:-}" ]; then
  export DISPLAY=:97
  Xvfb "$DISPLAY" -screen 0 1280x800x24 -nolisten tcp >/dev/null 2>&1 &
  XVFB_PID=$!
  sleep 2
fi
command -v xhost >/dev/null && xhost +local: >/dev/null 2>&1 || true

log "Imagem Arch limpa ($IMAGE)"
proxy_args=()
for v in http_proxy https_proxy HTTP_PROXY HTTPS_PROXY; do
  [ -n "${!v:-}" ] && proxy_args+=(--build-arg "$v=${!v}")
done
docker build --network host "${proxy_args[@]}" -t "$IMAGE" "$HERE/arch-smoke" >"$OUT/docker-build.log" 2>&1 \
  || { tail -20 "$OUT/docker-build.log"; fail "docker build"; }
docker run --rm "$IMAGE" bash -c 'pacman -Q gtk3 webkit2gtk-4.1 >/dev/null 2>&1' \
  && fail "a imagem de teste não deveria ter gtk3/webkit2gtk"

DATA=$(mktemp -d)
chmod 777 "$DATA"

log "Executando o AppImage (sem rede, usuário comum)"
# PID 1 é um bash que espera o app terminar e depois procura processos que tenham sobrado.
docker run -d --name "$NAME" --network none \
  --device /dev/fuse --cap-add SYS_ADMIN --security-opt apparmor=unconfined \
  -e DISPLAY="$DISPLAY" -v /tmp/.X11-unix:/tmp/.X11-unix \
  -v "$APPIMAGE":/opt/LawCRM.AppImage:ro -v "$DATA":/home/usuario/.local/share \
  "$IMAGE" bash -c '
    chmod 666 /dev/fuse   # padrão de um desktop Arch; em alguns hosts vem 600
    su usuario -c "DISPLAY=$DISPLAY /opt/LawCRM.AppImage"
    rc=$?
    sleep 2
    ps -eo pid=,stat=,comm= >/tmp/ps.txt   # sem subshell: só o PID 1 e o próprio ps devem aparecer
    if awk "\$1 != 1 && \$3 != \"ps\"" /tmp/ps.txt | grep -q .; then
      echo "PROCESSOS RESTANTES:"; cat /tmp/ps.txt; exit 99
    fi
    exit $rc' >/dev/null

LOGFILE() { ls "$DATA"/lawcrm/logs/lawcrm.*.log 2>/dev/null | head -1; }
for _ in $(seq 60); do
  if docker exec "$NAME" pgrep -f WebKitWebProcess >/dev/null 2>&1 && [ -n "$(LOGFILE)" ] && [ -f "$DATA/lawcrm/lawcrm.sqlite3" ]; then break; fi
  [ "$(docker inspect -f '{{.State.Running}}' "$NAME")" = true ] || fail "o app terminou sozinho"
  sleep 1
done
docker exec "$NAME" pgrep -f WebKitWebProcess >/dev/null || fail "WebView não iniciou em 60 s"
grep -q "iniciando LawCRM" "$(LOGFILE)" || fail "log sem 'iniciando LawCRM'"
[ -f "$DATA/lawcrm/lawcrm.sqlite3" ] || fail "banco não foi criado em ~/.local/share/lawcrm"
docker exec "$NAME" sh -c 'mount | grep -q "fuse.LawCRM"' || fail "AppImage não foi montado via FUSE"

sleep 5   # deixa a interface terminar de carregar
docker exec "$NAME" pgrep -f WebKitWebProcess >/dev/null || fail "WebView caiu após abrir"
command -v import >/dev/null && import -window root "$OUT/arch-appimage.png" || true
docker exec "$NAME" ps -eo pid,ppid,user,stat,comm >"$OUT/processos.txt"

grep -q "bandeja indisponível" "$(LOGFILE)" && fail "a libayatana-appindicator deveria vir dentro do AppImage"

log "Fechando a janela (WM_DELETE_WINDOW): deve continuar na bandeja"
python3 "$HERE/close-window.py" LawCRM || fail "janela LawCRM não encontrada"
sleep 3
[ "$(docker inspect -f '{{.State.Running}}' "$NAME")" = true ] || fail "fechar a janela deveria manter o app na bandeja"
docker exec "$NAME" pgrep -x lawcrm >/dev/null || fail "o processo do app sumiu"

log "Encerrando com SIGTERM (como no desligamento do sistema)"
docker exec "$NAME" pkill -TERM -x lawcrm || fail "processo lawcrm não encontrado"
for _ in $(seq 30); do
  [ "$(docker inspect -f '{{.State.Running}}' "$NAME")" = false ] && break
  sleep 1
done
[ "$(docker inspect -f '{{.State.Running}}' "$NAME")" = false ] || fail "o app não encerrou em 30 s"
docker logs "$NAME" >"$OUT/container.log" 2>&1
RC=$(docker inspect -f '{{.State.ExitCode}}' "$NAME")
[ "$RC" = 0 ] || { cat "$OUT/container.log"; fail "código de saída $RC"; }
grep -q "encerrando LawCRM" "$(LOGFILE)" || fail "log sem 'encerrando LawCRM'"
WAL="$DATA/lawcrm/lawcrm.sqlite3-wal"
[ ! -s "$WAL" ] || fail "WAL não foi esvaziado no encerramento"
cp "$(LOGFILE)" "$OUT/lawcrm.log"

log "OK: AppImage abriu no Arch limpo, sem rede, ficou na bandeja ao fechar e encerrou limpo no SIGTERM (código 0, sem processos restantes)."

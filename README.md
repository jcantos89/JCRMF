# LawCRM

CRM + Financeiro + Tarefas para pequenos escritórios de advocacia (1–20 advogados).
App desktop **local-first**: todos os dados ficam no seu computador. Sem nuvem, sem login, sem telemetria,
sem chamadas de rede em tempo de execução.

- **Stack:** Rust + Tauri v2 · Svelte 5 + TypeScript (Vite) · SQLite (`rusqlite`, bundled)
- **Plataformas:** Linux (AppImage x86_64), Windows (instalador NSIS x86_64). macOS fica para depois.

> Status: **Fase 7 (Configurações)** concluída — logo do escritório, backup e restauração em .zip, cópias de segurança automáticas, abrir pasta de dados, recomeçar/apagar dados.
> Veja [Roadmap](#roadmap).

---

## Rodar no Arch Linux

1. Baixe `lawcrm-<versão>-linux-x86_64.AppImage` na página de Releases.
2. Torne executável e rode:
   ```bash
   chmod +x lawcrm-*-linux-x86_64.AppImage
   ```
   ```bash
   ./lawcrm-*-linux-x86_64.AppImage
   ```
3. Se faltar o WebKitGTK (raro no Arch — já vem com a maioria dos desktops):
   ```bash
   sudo pacman -S webkit2gtk-4.1
   ```
4. (Opcional, só se um ícone de bandeja for adicionado no futuro):
   ```bash
   sudo pacman -S libappindicator-gtk3
   ```

Funciona também em Manjaro, EndeavourOS e CachyOS (mesmos pacotes).

### Limitação importante: WebKitGTK do sistema

O AppImage **não** embute o WebKitGTK — isso não é viável (é enorme e depende de GPU/GStreamer do sistema).
Ele usa o `webkit2gtk-4.1` instalado no host, presente por padrão em:
Arch e derivados, Ubuntu 22.04+, Debian 12+, Fedora 38+.
Distribuições mais antigas que só têm `webkit2gtk-4.0` **não** são suportadas.

## Rodar no Windows

Baixe e execute `lawcrm-<versão>-windows-x86_64-setup.exe`. A instalação é por usuário (não pede administrador).
Requer o **WebView2 Runtime** (já incluso no Windows 10 atualizado e no Windows 11; o instalador baixa se faltar).

## Onde ficam os dados

| SO      | Pasta                                         |
|---------|-----------------------------------------------|
| Linux   | `~/.local/share/lawcrm/` (ou `$XDG_DATA_HOME/lawcrm/`) |
| Windows | `%APPDATA%\seuescritorio\LawCRM\data\`        |

Conteúdo: `lawcrm.sqlite3` (banco), `logs/` (rotação diária, 14 arquivos, sem dados pessoais), `backups/`.

### Backup e restauração

Em **Configurações → Backup**:

- **Fazer backup…** salva um arquivo `lawcrm-backup-AAAA-MM-DD.zip` onde você escolher (pendrive, HD externo…).
  O .zip contém `manifest.json` (versão do app e do esquema, data, contagens) e `lawcrm.sqlite3`, uma cópia
  consistente do banco feita com `VACUUM INTO` (pode ser aberta em qualquer leitor de SQLite).
- **Restaurar de um arquivo…** valida o .zip (integridade do SQLite, tabelas esperadas, versão do esquema não
  mais nova que a do app) antes de substituir os dados. Backups de versões antigas são migrados na hora.
- **Cópias de segurança locais** em `backups/`: uma automática por dia ao abrir o app (guarda 7) e uma antes de
  cada restauração ou limpeza (guarda 10). Qualquer uma pode ser restaurada pela mesma tela.
- **Zona de perigo:** *Recomeçar com dados de exemplo* e *Apagar todos os dados* — ambas pedem confirmação,
  salvam uma cópia de segurança antes e mantêm as configurações do escritório (nome, OAB, cor, logo).

As cópias locais protegem contra erros, não contra perda ou defeito do computador: guarde backups fora dele.

---

## Compilar a partir do código

Pré-requisitos comuns: **Rust stable** (via rustup), **Node.js 20+** e o CLI do Tauri:

```bash
cargo install tauri-cli --version "^2" --locked
```

### Arch Linux

```bash
sudo pacman -S --needed base-devel webkit2gtk-4.1 gtk3 libsoup3 librsvg
```
```bash
make dev           # modo desenvolvimento (hot reload)
```
```bash
make build-linux   # = cargo tauri build --bundles appimage
```

O AppImage sai em `src-tauri/target/release/bundle/appimage/`.

### Ubuntu/Debian (equivalente, usado no CI)

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev librsvg2-dev patchelf build-essential
```

### Windows

1. **Visual Studio Build Tools** com a carga "Desenvolvimento para desktop com C++" (toolchain **MSVC**).
2. Rust com o target MSVC (padrão do rustup no Windows: `stable-x86_64-pc-windows-msvc`).
3. Node.js 20+.
4. WebView2 Runtime (já presente no Windows 10/11 atualizado).

```powershell
make build-windows   # ou: cargo tauri build --bundles nsis
```

O instalador sai em `src-tauri\target\release\bundle\nsis\`.

### Comandos úteis

| Comando              | O que faz                                          |
|----------------------|----------------------------------------------------|
| `make dev`           | `cargo tauri dev`                                  |
| `make build-linux`   | AppImage                                           |
| `make build-windows` | Instalador NSIS (rodar no Windows)                 |
| `make test`          | `cargo test` + `vitest`                            |
| `make check`         | `svelte-check`, `clippy -D warnings`, `cargo fmt --check` |
| `make icons`         | Regenera ícones a partir de `app-icon.png`         |

---

## Atalhos de teclado

| Atalho            | Ação                                   |
|-------------------|----------------------------------------|
| `Ctrl+K`          | Paleta de comandos / busca global      |
| `Ctrl+N`          | Novo registro na seção atual           |
| `Ctrl+Shift+T`    | Nova tarefa rápida (de qualquer tela)  |
| `Alt+1` … `Alt+6` | Dashboard, Clientes, Processos, Tarefas, Financeiro, Configurações |
| `Ctrl+E`          | Editar o registro aberto (ficha)       |
| `Ctrl+Enter` / `Ctrl+S` | Salvar o formulário do painel    |
| `/`               | Focar a busca da lista                 |
| `H` (campo de data) | Preenche a data de hoje              |
| `↑` `↓` / `Espaço` / `Enter` | Lista de tarefas: navegar / concluir / abrir |
| `↑` `↓` / `Espaço` / `Enter` | Lançamentos: navegar / dar baixa (recebido/pago) / abrir |
| `[` `]`           | Financeiro: período anterior / próximo |
| `←` `→` (gráfico focado) | Dashboard: percorre os meses do gráfico |
| `←` `→` (cartão no quadro) | Muda o status da tarefa          |
| `Esc`             | Fecha painel/paleta/diálogo            |

## Arquitetura

```
src/                     Frontend (Svelte 5 + TS)
  lib/api.ts             Único ponto de chamada ao backend (invoke)
  lib/format.ts          BRL, datas pt-BR
  lib/documents.ts       CPF/CNPJ/CNJ/CEP: máscaras e validação
  lib/components/        Shell, paleta, painel lateral, toasts
  routes/                Uma tela por seção
src-tauri/
  migrations/            SQL versionado (aplicado na inicialização)
  src/commands/          Comandos Tauri por domínio (finos)
  src/db/                Repositórios — todo SQL vive aqui
  src/domain/            Regras puras: dinheiro, CPF/CNPJ, CNJ, saldos
  src/backup.rs          Backup .zip, restauração, cópias de segurança e rotação
```

Diálogos de arquivo e "abrir pasta" são feitos pelo backend (plugins `dialog` e `opener`); o frontend não tem
permissão de acesso ao sistema de arquivos. O logo é reduzido para 256 px e regravado como PNG no próprio app
(remove metadados); o backend aceita só PNG/JPEG/WebP até 512 KB, conferindo a assinatura do arquivo.

Convenções: dinheiro sempre em centavos (`i64`); datas como texto ISO na fronteira e exibidas em `DD/MM/AAAA`;
erros chegam ao frontend como `{ code, message }` com mensagem em pt-BR.

CNPJ alfanumérico (Receita Federal, vigente desde julho/2026) já é aceito na validação.

Financeiro: cada lançamento é **Previsto** ou realizado (**Recebido** para receitas, **Pago** para despesas).
O saldo atual da conta considera só os realizados; o projetado inclui os previstos. Previstos com data passada
aparecem como em atraso. A categoria **Honorários** é do sistema (alimenta o indicador de honorários) e não pode
ser renomeada nem excluída; renomear outras categorias atualiza os lançamentos existentes.

## Roadmap

1. ✅ Fundação
2. ✅ Clientes (CRUD, máscara/validação CPF/CNPJ, ficha do cliente, dados de exemplo)
3. ✅ Processos (máscara e DV do CNJ, status, andamentos em linha do tempo)
4. ✅ Tarefas (lista por prazo e quadro, hoje/atrasadas, criação rápida vinculada à tela)
5. ✅ Financeiro (contas e saldos, lançamentos previstos/realizados, categorias, resumo do período, resultado por cliente/processo)
6. ✅ Dashboard (tarefas de hoje/atrasadas, vencimentos com baixa, saldo em contas, andamentos recentes, receitas × despesas em 12 meses)
7. ✅ Configurações (logo, backup/restauração .zip com validação, cópias automáticas, abrir pasta de dados, recomeçar/apagar)
8. Empacotamento e release (AppImage + NSIS, CI)

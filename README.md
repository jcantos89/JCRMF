# LawCRM

CRM + Financeiro + Tarefas para pequenos escritórios de advocacia (1–20 advogados).
App desktop **local-first**: todos os dados ficam no seu computador. Sem nuvem, sem login, sem telemetria.
A única conexão à internet é a consulta às publicações do DJEN (aba Andamentos), que envia só o número da OAB,
a UF e o período; todo o resto funciona offline. Os botões de WhatsApp apenas abrem o WhatsApp (site ou
aplicativo) com a mensagem pronta; o LawCRM não envia nada.

- **Stack:** Rust + Tauri v2 · Svelte 5 + TypeScript (Vite) · SQLite (`rusqlite`, bundled)
- **Plataformas:** Linux (AppImage x86_64), Windows (instalador NSIS x86_64). macOS fica para depois.

> Status: **versão 0.2.1** — contrato de honorários completo com IBS/CBS, contribuição previdenciária e juros
> do parcelamento, cobrança e parabéns pelo WhatsApp, aniversariantes, administrador da PJ nas peças,
> municípios por UF, e cadastro de processo e cliente direto dos Andamentos e da tarefa. Na 0.2.0: Andamentos
> com as publicações do DJEN (CNJ), iniciar com o sistema, procuração e declaração de hipossuficiência.
> Na 0.1.1: qualificação de clientes e advogados, processos
> extrajudiciais, lembretes e bandeja, contratos parcelados com aviso de cobrança, NFS-e e exportação para o
> contador.
> Novidades em [CHANGELOG.md](CHANGELOG.md); veja também o [Roadmap](#roadmap).

---

## Rodar no Arch Linux

1. Baixe `lawcrm-<versão>-linux-x86_64.AppImage` na página de Releases (confira com o `SHA256SUMS.txt`):
   ```bash
   sha256sum -c --ignore-missing SHA256SUMS.txt
   ```
2. Torne executável e rode:
   ```bash
   chmod +x lawcrm-*-linux-x86_64.AppImage
   ```
   ```bash
   ./lawcrm-*-linux-x86_64.AppImage
   ```
3. Se aparecer *"Cannot mount AppImage, please check your FUSE setup"*, instale o FUSE 2:
   ```bash
   sudo pacman -S fuse2
   ```

Funciona também em Manjaro, EndeavourOS e CachyOS. Não precisa instalar `webkit2gtk`.

### O que vai dentro do AppImage e o que vem do sistema

O AppImage é gerado pelo `tauri build --bundles appimage` (sem empacotamento manual) e **traz o WebKitGTK 4.1,
o GTK 3 e suas dependências como bibliotecas dinâmicas** (`.so` dentro da imagem — nada é linkado estaticamente).
Do sistema ele usa só o que todo desktop Linux já tem e que não pode ser embutido com segurança:
glibc, X11/Wayland, Mesa (libGL/EGL/GBM, libdrm), fontconfig/freetype/harfbuzz/fribidi, o banco MIME
(`shared-mime-info`) e o FUSE 2. A `libayatana-appindicator` (ícone da bandeja) vai dentro do AppImage.

Áudio/vídeo do WebKit (GStreamer) não é embutido — o app não usa mídia. A mensagem
*"GStreamer element appsink not found"* no terminal é inofensiva.

**Verificado** num Arch Linux limpo (container `archlinux:latest` só com as bibliotecas acima, **sem**
`gtk3`/`webkit2gtk`, **sem rede**, usuário comum, AppImage montado via FUSE): o app abre, cria o banco em
`~/.local/share/lawcrm/`, cria o ícone da bandeja, continua rodando ao fechar a janela e, ao receber SIGTERM
(desligamento do sistema), encerra com código 0, sem processos restantes e com o WAL do SQLite zerado.
O mesmo teste roda no CI a cada push (`scripts/smoke-appimage-arch.sh`).

## Rodar no Windows

Baixe e execute `lawcrm-<versão>-windows-x86_64-setup.exe`. A instalação é por usuário (não pede administrador)
e vai para `%LOCALAPPDATA%\LawCRM`.

- O instalador ainda **não é assinado**: o SmartScreen pode mostrar "O Windows protegeu o computador".
  Clique em **Mais informações → Executar assim mesmo** (confira antes o SHA-256 com o `SHA256SUMS.txt`).
- Requer o **WebView2 Runtime**, que já vem no Windows 11 e no Windows 10 atualizado. Só se ele faltar, o
  instalador baixa o runtime da Microsoft (só na instalação).
- **Desinstalar** (Configurações do Windows → Aplicativos) remove o programa mas **mantém seus dados** em
  `%APPDATA%\seuescritorio\LawCRM\data\`. Faça um backup antes se for trocar de computador.

O CI instala, abre, fecha e desinstala o app num Windows limpo a cada push (`scripts/smoke-windows.ps1`).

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
  cada restauração, limpeza ou atualização do app que mude a estrutura do banco (guarda 10). Qualquer uma pode
  ser restaurada pela mesma tela.
- **Zona de perigo:** *Recomeçar com dados de exemplo* e *Apagar todos os dados* — ambas pedem confirmação,
  salvam uma cópia de segurança antes e mantêm as configurações do escritório (nome, cor, logo).

As cópias locais protegem contra erros, não contra perda ou defeito do computador: guarde backups fora dele.

### Levar os dados para outro computador

Em **Configurações → Levar para outro computador**:

1. No computador de origem, **Exportar todos os dados…** gera `lawcrm-dados-completos-AAAA-MM-DD.zip`
   (clientes, processos, tarefas, financeiro, advogados, configurações e logo).
2. No computador de destino, instale o LawCRM e use **Importar dados…** (também na tela inicial, quando o app
   está vazio). O arquivo é conferido e os dados vão para a pasta certa automaticamente; se já houver dados,
   o app pede confirmação e salva uma cópia de segurança antes.

O arquivo é o mesmo formato do backup e contém dados pessoais: transporte-o com cuidado e apague-o depois.

## Qualificação para peças

- **Clientes (pessoa física):** sexo, estado civil, nacionalidade, profissão, RG e órgão emissor, além de CPF,
  endereço, e-mail e telefone. O botão **Copiar qualificação** na ficha do cliente copia, por exemplo:
  > Ana Beatriz Costa, brasileira, em união estável, enfermeira, inscrita no CPF n.º 345.678.912-28, portadora do
  > RG n.º 14.359.656-2 DETRAN/RJ, residente e domiciliada na Rua Exemplo, 174, Rio de Janeiro/RJ, CEP 20040-002,
  > endereço eletrônico ana.costa@email.com, telefone (21) 99876-5432.

  Gênero (inscrito/inscrita, portador/portadora, domiciliado/domiciliada, brasileiro/brasileira, casado/casada)
  segue o campo Sexo; sem ele, sai "inscrito(a)". Dados que faltam são omitidos e o app avisa quais são.
  Pessoa jurídica sai como "pessoa jurídica de direito privado, inscrita no CNPJ sob o n.º …, com sede na …".
  Com o **administrador** (quem assina pela empresa) preenchido, acrescenta ", neste ato representada por seu
  sócio-administrador, …" com a qualificação completa da pessoa física; a procuração, a declaração e o contrato
  saem assinados por ele ("p.p.").
  As **observações internas** nunca entram na qualificação.
- **Advogados** (Configurações → Advogados; todos os campos obrigatórios): nome completo, OAB/UF, sexo, estado civil,
  endereço do escritório e e-mail. **Copiar qualificação** (também na ficha do processo, no responsável):
  > Camila Nogueira Pires, brasileira, divorciada, inscrita na OAB n.º 198.443/RJ, com endereço profissional na
  > Rua Boa Vista, 254, 9º andar, Centro, São Paulo/SP, CEP 01014-000, endereço eletrônico camila@exemplo.adv.br,
  > onde recebe intimações.

  Advogados vindos da versão 0.1.0 aparecem como "cadastro incompleto" até serem editados. Um advogado com
  processos pode ser desativado (sai das listas de escolha), mas não excluído.

### Ferramentas do cliente: procuração e declaração de hipossuficiência

Na ficha do cliente, o botão **Ferramentas** tem:

- **Gerar procuração**: escolha os advogados outorgados (vem marcado o responsável pelos processos ativos do
  cliente) e marque os poderes. Na cláusula geral há *foro em geral (ad judicia)* e *extrajudicial (et extra)*.
  Os poderes especiais (CPC art. 105) são: substabelecer, receber citação, confessar, reconhecer a procedência do
  pedido, transigir, desistir, renunciar ao direito, receber e dar quitação, firmar compromisso, levantar alvarás e
  declarar hipossuficiência. O campo **Poderes específicos** recebe texto livre (ex.: representação perante o INSS
  ou para um ato determinado). O texto completo usa a qualificação do cliente e dos advogados, com a concordância
  certa (outorgante/outorgada, procurador/procuradores). Fecha com a cidade do endereço do cliente, a data de hoje
  por extenso e a linha de assinatura, e vai direto para a **área de transferência**. Os poderes ficam
  **marcados na ficha** (data e advogados), e a próxima procuração já abre com eles.
- **Declaração de hipossuficiência**: gera e copia a declaração (CF art. 5º, LXXIV; CPC arts. 98 e 99; Lei
  7.115/1983) com a qualificação, a cidade do cliente e a data de hoje.

Se faltar algo no cadastro, como cidade, RG ou estado civil, o texto sai assim mesmo e o app avisa o que completar.

## Lembretes e bandeja

- Na tarefa, informe **data e hora** do prazo e escolha o **Lembrete**: 5, 10, 15, 20, 25 ou 30 minutos, 1 hora,
  5 horas, 1 dia ou 1 semana antes. Na hora certa aparece uma **notificação do sistema** (e um aviso dentro do app);
  clicar nela abre a tarefa. Cada lembrete aparece uma vez; mudar a data, a hora ou a antecedência o rearma.
  Tarefas concluídas não avisam. Lembretes perdidos com o app fechado aparecem ao abrir, se o prazo não passou há
  mais de 24 horas.
- Os lembretes só chegam com o LawCRM rodando. Por isso, **fechar a janela mantém o app na bandeja** do sistema
  (dá para desligar em Configurações → Inicialização, lembretes e bandeja). Para encerrar: **Sair** no menu do ícone da bandeja,
  `Ctrl+Q`, ou `lawcrm --quit` num terminal/script. Abrir o LawCRM de novo só traz a janela de volta (uma única
  instância) — isso vale também onde o ícone da bandeja não aparece, como o GNOME sem a extensão AppIndicator.
- **Iniciar com o sistema** (Configurações → Inicialização, lembretes e bandeja) abre o LawCRM ao entrar no
  computador, direto na bandeja, sem abrir a janela. Assim os lembretes e a busca diária no DJEN funcionam sem
  precisar abrir o app. No Windows ele entra na inicialização do usuário; no Linux, em
  `~/.config/autostart/LawCRM.desktop`, apontando para o AppImage. Se o AppImage mudar de pasta, desligue e
  ligue a opção de novo.
- **Testar notificação** em Configurações confere se o sistema exibe os avisos.
- Linux: sem `libayatana-appindicator`/`shared-mime-info` no sistema (o AppImage já traz a primeira), o app roda
  sem bandeja e fechar a janela encerra. Desligamento do sistema (SIGTERM) encerra o app de forma limpa.

## Contratos, cobrança e exportação para o contador

- **Financeiro → Contratos → Novo contrato**: cliente, processo (opcional), descrição e **honorários**.
  - **Tributos**: as caixas de **IBS/CBS (7,35%)** e **contribuição previdenciária (11%)** calculam cada valor
    sobre os honorários e o somam ao preço final ao cliente (desmarque o que não se aplica).
  - **Juros do parcelamento**: sem juros ou com **juros simples de 1% ao mês** pelo número de parcelas — por
    exemplo, R$ 12.000,00 em 12× com juros = 12 parcelas de R$ 1.120,00.
  - **À vista**: um recebimento na data informada, marcado como recebido ou a receber.
  - **Parcelado**: informe o número de parcelas (2 a 120). O preço final é dividido em partes iguais (os centavos que
    sobram vão para a última) e **cada parcela exige a data de vencimento** — as datas vêm sugeridas mês a mês e
    podem ser alteradas uma a uma. Marque se a 1ª parcela já foi paga; as demais entram como **recebíveis
    futuros** (Previsto) na data de cada vencimento.
  - A baixa é sempre **manual** (botão Receber no contrato ou nos lançamentos). Cada parcela é um lançamento
    comum: dá para ajustar valor, data, conta e NFS-e de uma só. O contrato mostra total, recebido, a receber e
    em atraso. Só é possível excluir um contrato sem parcelas recebidas.
- **Contrato completo**: ao registrar (ou pelo botão **Gerar contrato completo** no contrato), o texto
  integral do contrato de honorários vai para a área de transferência, pronto para colar no editor de texto:
  qualificação do cliente (PJ com o administrador que assina) e do advogado contratado, objeto e processo,
  obrigações das partes, honorários e tributos, sucumbência, forma de pagamento com as parcelas, mora (multa,
  juros pro rata die e correção pelo IPCA/INPC/IGP-M — 10%, 1% a.m. e IPCA por padrão, editáveis), vencimento
  antecipado, título executivo (art. 24 do EAOAB e art. 784, III, do CPC), despesas, rescisão, LGPD, foro,
  assinaturas e testemunhas. Revise antes de assinar; o app avisa o que faltou no cadastro.
- **Cobrança pelo WhatsApp**: recebimentos em atraso têm o botão de cobrança (Dashboard, ficha do cliente e
  Financeiro, onde a situação **Em atraso** filtra só os vencidos). Abre o WhatsApp no telefone do cliente com a
  mensagem pronta (valor, vencimento e dias de atraso); o envio é sempre seu.
- **Aniversários**: com a data de nascimento do cliente, o Dashboard mostra os aniversariantes dos próximos 7
  dias, uma notificação aparece no dia (a partir das 9h, uma vez por ano) e o botão de parabéns abre o
  WhatsApp com a mensagem.
- **Aviso de cobrança**: na véspera do vencimento de qualquer receita ainda prevista, a partir das 9h, aparece uma
  notificação do sistema “Cobrar cliente: …”; clicar abre o lançamento. Se o app estava fechado na véspera, o
  aviso sai no dia do vencimento. Cada recebível avisa uma vez; mudar a data rearma o aviso.
- **NFS-e**: receitas têm o campo opcional *Nº da NFS-e* (até 30 caracteres), à espera da integração futura
  com a NFS-e nacional/CBS.
- **Exportar para o contador** (botão no Financeiro), por ano ou período:
  - **XML — livro-caixa completo**: escritório e advogados, resumo, e cada lançamento com situação, categoria,
    conta, meio de pagamento, NFS-e, cliente com CPF/CNPJ, processo e contrato/parcela. Valores com ponto
    decimal, datas AAAA-MM-DD, UTF-8. Não existe leiaute oficial da Receita para livro-caixa em XML; este é um
    formato aberto (`<lawcrm-financeiro versao="1">`) para sistemas contábeis e planilhas.
  - **CSV — Carnê-Leão Web**: segue o leiaute oficial de *Escrituração → Importar Escrituração* (modelos da
    Receita Federal de 2025): `;` como separador, sem aspas, DD/MM/AAAA, valores `1234,56`, ISO-8859-1, um ano
    por vez e até 1.000 linhas por arquivo (arquivos maiores são divididos). Gera
    `…-rendimentos.csv` — honorários **recebidos** como trabalho não assalariado (`R01.001.001`), ocupação
    Advogado (`241`), com o CPF (titular e beneficiário) ou o CNPJ do cliente, sem IRRF — e `…-pagamentos.csv`
    com as despesas pagas de **Aluguel** (`P10.01.00002`), **Material de escritório** (`P10.01.00012`) e
    **Salários** (`P10.01.00013`) do plano de contas padrão. Ficam de fora (e o app avisa quantos): recebimentos
    sem CPF/CNPJ válido do cliente, reembolsos de custas, valores a receber e despesas de outras categorias.
    Revise com o contador antes de importar — retenções de IRRF e outras despesas dedutíveis não são tratadas.

## Andamentos: publicações do DJEN

A aba **Andamentos** (`Alt+6`) traz as publicações do **DJEN — Diário de Justiça Eletrônico Nacional** (CNJ),
de **todos os tribunais do país**, para os advogados cadastrados em Configurações com **OAB e UF**.

- **Atualizar** (ou `F5`) consulta a API pública do DJEN (`comunicaapi.pje.jus.br`) no período escolhido no topo,
  por advogado ativo, usando apenas o número da OAB e a UF. Ao abrir o app, uma busca automática por dia traz o
  que saiu desde a última consulta (na primeira vez, os últimos 15 dias). Períodos de até 1 ano.
- As publicações ficam **salvas no computador** e podem ser lidas sem internet; buscar de novo atualiza, sem
  duplicar. Só aparecem publicações dos advogados cadastrados; há filtro por advogado, por período, busca no
  texto/processo/cliente e "só não lidas". O número de não lidas aparece no menu lateral.
- Cada publicação é ligada ao **processo e ao cliente** pelo número CNJ, quando o processo está cadastrado.
- **Transformar em tarefa**: escolha o prazo em **dias úteis** (5, 10, 15, 30 ou outro). O app calcula a data
  de publicação (dia útil seguinte à disponibilização), o início e o vencimento do prazo, pulando fins de
  semana, feriados nacionais (inclusive Carnaval, Sexta-feira Santa e Corpus Christi) e o recesso forense de
  20/12 a 20/01 (CPC arts. 219, 220 e 224), e **sugere a urgência** pelos dias úteis restantes (até 2: Urgente;
  até 5: Alta; até 10: Média; acima: Baixa). Vencimento e urgência podem ser alterados. A tarefa nasce
  **Pendente**, com processo, cliente e o advogado intimado como responsável. O cálculo é uma estimativa:
  confira feriados locais e suspensões do tribunal.
- **Ver publicação**: texto completo, partes, órgão e classe; copiar o texto, abrir o documento no site do
  tribunal ou a certidão do DJEN no navegador.
- A API do DJEN só aceita conexões **do Brasil**: com VPN para o exterior, a consulta é recusada (erro 403).

## Processos judiciais e extrajudiciais

Cada processo é **judicial** (número CNJ validado, opcional antes da distribuição) ou **extrajudicial**
(número/protocolo livre, órgão ou cartório). Áreas: Cível, Trabalhista, Criminal, Tributário, Família,
Previdenciário, Empresarial, Consumidor, Ambiental, Fazenda Pública, JEC (Juizado Especial Cível),
JEFAZ (Juizado Especial da Fazenda Pública), Administrativo.

---

## Compilar a partir do código

Pré-requisitos comuns: **Rust stable** (via rustup) e **Node.js 22+**. A CLI do Tauri vem do `npm ci`
(devDependency) — não precisa de `cargo install`.

### Arch Linux

```bash
sudo pacman -S --needed base-devel webkit2gtk-4.1 gtk3 libsoup3 librsvg libayatana-appindicator
```
```bash
make dev           # modo desenvolvimento (hot reload)
```
```bash
make build-linux   # = npx tauri build --bundles appimage
```
```bash
make smoke-linux   # abre o AppImage num Arch limpo (requer Docker) e confere o encerramento
```

O AppImage sai em `src-tauri/target/release/bundle/appimage/`.

### Ubuntu/Debian (equivalente, usado no CI)

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev librsvg2-dev patchelf libayatana-appindicator3-dev build-essential
```

### Windows

1. **Visual Studio Build Tools** com a carga "Desenvolvimento para desktop com C++" (toolchain **MSVC**).
2. Rust com o target MSVC (padrão do rustup no Windows: `stable-x86_64-pc-windows-msvc`).
3. Node.js 22+.
4. WebView2 Runtime (já presente no Windows 10/11 atualizado).

```powershell
make build-windows   # ou: npx tauri build --bundles nsis
```

O instalador sai em `src-tauri\target\release\bundle\nsis\`.

### CI e lançamento de versões

- **`ci.yml`** (todo push e PR): tipos e testes do frontend, `cargo fmt`, `clippy -D warnings`, testes Rust,
  versões alinhadas; depois **`build.yml`** gera o AppImage e o instalador NSIS, roda os testes Rust também no
  Windows e os testes de fumaça dos dois sistemas. Os instaladores ficam nos *artifacts* do run.
- **`release.yml`** (tags `v*`): confere que a tag é igual à versão do app e que o `CHANGELOG.md` tem a seção
  da versão, roda o mesmo `build.yml` e cria um **rascunho de release** com os dois instaladores, o
  `SHA256SUMS.txt` e as notas tiradas do [CHANGELOG](CHANGELOG.md). Revise e publique pelo GitHub.

Para lançar a versão 0.2.0:

```bash
make version V=0.2.1   # atualiza package.json, Cargo.toml, Cargo.lock e tauri.conf.json
```

Escreva a seção `## [0.2.1]` no `CHANGELOG.md` (confira com `scripts/release-notes.sh 0.2.1`) e então:
```bash
git commit -am "Versão 0.2.1" && git tag v0.2.1 && git push && git push origin v0.2.1
```

### Comandos úteis

| Comando              | O que faz                                          |
|----------------------|----------------------------------------------------|
| `make dev`           | `npx tauri dev`                                    |
| `make build-linux`   | AppImage                                           |
| `make build-windows` | Instalador NSIS (rodar no Windows)                 |
| `make smoke-linux`   | Teste de fumaça do AppImage num Arch limpo (Docker) |
| `make test`          | `cargo test` + `vitest`                            |
| `make check`         | versões, `svelte-check`, `clippy -D warnings`, `cargo fmt --check` |
| `make version V=x.y.z` | Muda a versão nos três arquivos               |
| `make icons`         | Regenera ícones a partir de `app-icon.png`         |

---

## Atalhos de teclado

| Atalho            | Ação                                   |
|-------------------|----------------------------------------|
| `Ctrl+K`          | Paleta de comandos / busca global      |
| `Ctrl+N`          | Novo registro na seção atual           |
| `Ctrl+Shift+T`    | Nova tarefa rápida (de qualquer tela)  |
| `Alt+1` … `Alt+7` | Dashboard, Clientes, Processos, Tarefas, Financeiro, Andamentos, Configurações |
| `Ctrl+E`          | Editar o registro aberto (ficha)       |
| `Ctrl+Enter` / `Ctrl+S` | Salvar o formulário do painel    |
| `/`               | Focar a busca da lista                 |
| `H` (campo de data) | Preenche a data de hoje              |
| `↑` `↓` / `Espaço` / `Enter` | Lista de tarefas: navegar / concluir / abrir |
| `↑` `↓` / `Espaço` / `Enter` | Lançamentos: navegar / dar baixa (recebido/pago) / abrir |
| `[` `]`           | Financeiro: período anterior / próximo |
| `F5`              | Andamentos: buscar publicações no DJEN |
| `←` `→` (gráfico focado) | Dashboard: percorre os meses do gráfico |
| `←` `→` (cartão no quadro) | Muda o status da tarefa          |
| `Esc`             | Fecha painel/paleta/diálogo            |
| `Ctrl+Q`          | Sair do LawCRM (mesmo com a bandeja ativa) |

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
  src/djen.rs            Cliente da API do DJEN (única parte com acesso à internet)
  src/andamentos.rs      Sincronização das publicações (botão Atualizar e busca diária)
scripts/                 Testes de fumaça (Arch limpo via Docker, Windows) e checagem de versão
.github/workflows/       ci.yml (todo push), build.yml (instaladores + fumaça), release.yml (tags)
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
8. ✅ Empacotamento e release (AppImage + NSIS, testes de fumaça em Arch limpo e Windows, CI, release por tag) — **v0.1.0**
9. ✅ Cadastros e qualificação (qualificação de clientes e advogados, advogados em Configurações, processos extrajudiciais e novas áreas, exportar/importar todos os dados)
10. ✅ Lembretes de tarefas (hora do prazo, antecedência de 5 min a 1 semana, notificação do sistema que abre a tarefa) e modo bandeja (instância única, Sair/Ctrl+Q/--quit, encerramento limpo no SIGTERM)
11. ✅ Financeiro: contratos à vista/parcelados com recebíveis futuros, aviso de cobrança na véspera, NFS-e, exportação XML e CSV do Carnê-Leão Web
12. ✅ Versão 0.1.1 — **v0.1.1**
13. ✅ Andamentos: publicações do DJEN por OAB/UF, guardadas localmente, transformar em tarefa com prazo em dias úteis
14. ✅ Iniciar com o sistema e Ferramentas do cliente (procuração com poderes marcados, declaração de hipossuficiência)
15. ✅ Versão 0.2.0 — **v0.2.0**
16. ✅ Cadastros: aniversário, administrador da PJ nas peças, municípios por UF, cobrança e parabéns pelo WhatsApp, painel Voltar
17. ✅ Contrato completo com tributos e juros; processo e cliente a partir dos Andamentos e da tarefa
18. ✅ Versão 0.2.1 — **v0.2.1**

## Créditos de dados

- Lista de municípios por UF: códigos e nomes do **IBGE**, a partir do conjunto público
  [kelvins/municipios-brasileiros](https://github.com/kelvins/municipios-brasileiros) (licença MIT), embutida no
  app (`src/lib/municipios.json`) — sem consulta à internet.

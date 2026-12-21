# Histórico de versões

Formato: uma seção por versão, da mais nova para a mais antiga. O texto da seção vira a descrição
do rascunho de release no GitHub (veja `.github/workflows/release.yml`).

## [0.2.0] — 2026-12-21

Atualização sem perda de dados: ao abrir, o LawCRM guarda uma cópia do banco antigo
(`antes-de-atualizar-….zip`, na pasta de backups) e só então converte para o novo formato.

### Andamentos (DJEN)
- Nova aba **Andamentos** (`Alt+6`; Configurações passa a `Alt+7`) com as publicações do **DJEN — Diário
  de Justiça Eletrônico Nacional** (CNJ), de **todos os tribunais**, buscadas só pelo número da OAB e a UF
  dos advogados cadastrados.
- Botão **Atualizar** (`F5`) para o período escolhido e busca automática uma vez por dia ao abrir o app.
  É a única parte do LawCRM que usa a internet; o serviço do CNJ só aceita conexões do Brasil.
- Publicações **salvas no computador** (leitura sem internet, sem duplicar), ligadas ao processo e ao
  cliente pelo número CNJ. Filtros por período, advogado, texto e não lidas; contador de não lidas no menu.
- **Transformar em tarefa**: prazo em dias úteis (5, 10, 15, 30 ou outro) contado da publicação, sem fins de
  semana, feriados nacionais e recesso forense; vencimento e **urgência sugerida** editáveis; tarefa
  pendente com processo, cliente e advogado intimado.
- **Ver publicação**: texto completo, copiar, abrir no tribunal ou a certidão do DJEN.

### Clientes
- Botão **Ferramentas** na ficha do cliente:
  - **Gerar procuração**: advogados outorgados, cláusula ad judicia / et extra, poderes especiais do CPC
    art. 105 em caixas de marcar e poderes específicos em texto livre. O texto sai com a qualificação
    completa, a cidade do cliente e a data por extenso, direto na área de transferência. Os poderes ficam
    **marcados na ficha** do cliente.
  - **Declaração de hipossuficiência**, pronta para colar.

### Configurações
- **Iniciar com o sistema**: o LawCRM abre ao entrar no computador, direto na bandeja.

## [0.1.1] — 2026-12-21

Atualização sem perda de dados: ao abrir, o LawCRM guarda uma cópia do banco antigo
(`antes-de-atualizar-….zip`, na pasta de backups) e só então converte para o novo formato.

### Clientes e advogados
- Novos campos no cliente: sexo, RG e órgão emissor, nacionalidade, profissão e estado civil.
  Observações internas continuam.
- Botão **Copiar qualificação**: gera o parágrafo completo para petições
  (nome, nacionalidade, estado civil, profissão, CPF, RG, endereço, e-mail e telefone), com
  concordância de gênero (inscrito/inscrita, portador/portadora…).
- **Advogados** em Configurações: nome, OAB/UF, sexo, estado civil, endereço do escritório e
  e-mail obrigatórios, com **Copiar qualificação do advogado** (“…, onde recebe intimações”).

### Processos
- Processo **judicial** ou **extrajudicial**; novas áreas: Ambiental, Fazenda Pública, JEC, JEFAZ e
  Administrativo.
- **Advogado responsável** escolhido entre os cadastrados em Configurações.

### Tarefas
- Hora do prazo e **lembrete** com notificação do sistema: 5, 10, 15, 20, 25 ou 30 minutos,
  1 hora, 5 horas, 1 dia ou 1 semana antes. Clicar na notificação abre a tarefa.
- Fechar a janela mantém o app na **bandeja** para os lembretes chegarem (pode ser desligado).
  Sair: menu da bandeja, `Ctrl+Q` ou `lawcrm --quit`. Uma única instância aberta.

### Financeiro
- **Contratos**: valor total à vista ou parcelado; cada parcela com vencimento próprio; a 1ª pode
  já entrar como paga; as demais viram recebíveis futuros. Baixa sempre manual.
- **Aviso de cobrança** na véspera do vencimento de toda receita ainda não recebida.
- Campo **Nº da NFS-e** nas receitas (opcional).
- **Exportar para o contador**: XML do livro-caixa completo e CSV no leiaute oficial de
  importação do **Carnê-Leão Web**.

### Dados
- **Exportar todos os dados** num único arquivo e **Importar dados** no outro computador — o
  arquivo vai para a pasta certa automaticamente.

### Requisitos no Linux
- Para a bandeja: `libayatana-appindicator` (já vai dentro do AppImage) e `shared-mime-info`
  (presente em praticamente todas as instalações com desktop). Sem eles o app funciona, sem bandeja.

## [0.1.0] — primeira versão

Clientes, processos, tarefas, financeiro, dashboard, configurações e backup. AppImage para Linux
e instalador para Windows.

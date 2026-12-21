# Histórico de versões

Formato: uma seção por versão, da mais nova para a mais antiga. O texto da seção vira a descrição
do rascunho de release no GitHub (veja `.github/workflows/release.yml`).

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

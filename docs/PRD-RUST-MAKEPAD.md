# PRD — Suap.ifal Mobile em Rust e Makepad

| Campo | Definição |
| --- | --- |
| Status da PRD | Completa como plano de migração; decisões de produto e validações pendentes estão registradas abaixo |
| Status da implementação | Em implementação incremental (fase 0 e base da fase 1) |
| Referência da análise funcional | Branch `main`, commit `de9b37b` |
| Público | Estudantes do IFAL que consultam dados acadêmicos e utilizam serviços SUAP/SIGAA pelo celular |
| Plataforma inicial | Android. Compatibilidade atual a preservar a partir da API 24, sujeita à validação técnica do Makepad |
| Idioma | Português do Brasil |
| Entrega | APK Android com núcleo Rust, interface Makepad, integrações do sistema e migração comprovada |
| Escopo futuro | Avaliar iOS em projeto próprio após a entrega Android. O núcleo compartilhado deve permitir outros adaptadores |

## 1. Objetivo

Entregar o fluxo diário completo do app mobile com interface Makepad e lógica de domínio, parsing, sincronização e persistência em Rust. O aluno deve conseguir abrir o último boletim, horários e avisos sem rede, atualizar a conta com feedback por módulo e acessar os serviços institucionais que já usa. A interface será refeita com hierarquia, layout e componentes atuais, rápidos e intuitivos, mantendo referências visuais reconhecíveis da versão antiga — como a paleta institucional azul e verde e a linguagem acadêmica — sem copiar suas telas. O login continua ocorrendo com os serviços oficiais. A rede social permanece dependente de configuração Firebase e adesão do usuário.

A primeira entrega técnica é uma fatia interna. A substituição da versão distribuída exige paridade dos fluxos ativos e atualização instalada comprovada. Novas funcionalidades acadêmicas, desktop, iOS e criação de servidor intermediário ficam fora desta entrega.

### Estado atual da implementação

- O workspace Rust já contém o domínio acadêmico, o parser do boletim com fixture sanitizada e a coordenação de sincronização em primeiro plano, com testes unitários.
- O crate SQLite salva o cache de boletim por conta e período, registra a última atualização válida na mesma transação, protege o cache contra respostas vazias e preserva favoritos. Ainda falta conectá-lo ao diretório privado Android e comprovar leitura após reinício do app.
- A interface Makepad foi atualizada com identidade azul e verde SUAP/IFAL, hierarquia mobile mais clara e um resumo do boletim com média e quantidade de disciplinas calculadas pelo parser. As fixtures permanecem identificadas como demonstração.
- Os atalhos do painel para Boletim, Horários e Avisos agora são ações navegáveis e abrem suas respectivas áreas; a navegação inferior continua disponível em todas as telas.
- O app implementa o handshake GET/POST oficial e solicita o boletim com a sessão de cookies do adaptador Android. A WebView nativa para CAPTCHA/verificação foi integrada; no CI #133, a barra do portal foi renderizada e o app permaneceu ativo ao fechar a WebView. Uma execução anterior encerrou por `LOW_MEMORY` no emulador, então o comportamento em aparelho físico ainda precisa de homologação. Ainda falta validar o login real com conta autorizada, armazenamento seguro da sessão/credenciais e conexão do SQLite ao diretório privado Android. Horários e avisos ainda usam amostras.
- Esta revisão aproxima o painel da linha do app antigo: saudação acadêmica, próxima aula, resumo compacto e navegação inferior flutuante azul/verde. O formulário abre ao tocar em “Entrar”. As capturas do emulador confirmaram o painel, o login expandido e o retorno da aba Perfil ao mesmo formulário.
- A navegação Makepad inclui a aba Perfil inspirada na hierarquia de `ui/ProfileScreen.kt`: identidade acadêmica, privacidade, dados acadêmicos, aparência/notificações, contas SUAP/SIGAA e diagnóstico. A matrícula só aparece depois da autenticação e fica oculta por padrão. O login pelo Perfil abre o formulário existente. Tema, notificações, dados pessoais do portal, credenciais SIGAA e ações avançadas ainda estão em migração e aparecem identificadas dessa forma.
- O job Android compila e publica `suap-mobile-android-arm64`. A execução #133 confirmou instalação e abertura no emulador Android 15/API 35 com página de memória de 16 KB, as cinco abas com conteúdo distinto, rolagem do Perfil, controle de privacidade, os dois acessos ao login e abertura/fechamento da WebView. Diagnósticos Android também foram encontrados em `Documents/SUAP`. O login real, a persistência Android e a confirmação física no Galaxy A17 Android 17 continuam pendentes. API 24 permanece como requisito a validar, não como compatibilidade comprovada.
- O smoke test do CI verifica gestos verticais nas telas cujo conteúdo excede o viewport, agora incluindo o Perfil. A execução em emulador Android 15/API 35 com páginas de 16 KB usa a biblioteca ARM64 por tradução no emulador x86_64; isso não confirma suporte a todos os modelos. A validação física no Galaxy A17 Android 17 e uma matriz de aparelhos mais ampla continuam pendentes.
- A navegação vertical usa gestos de toque em todas as páginas roláveis e mantém a barra inferior fixa. Como o `ScrollYView` do Makepad 1.0 recebe eventos de rolagem e o backend Android entrega atualizações de toque, a camada mobile converte o deslocamento do dedo em evento de rolagem. O smoke test do CI compara capturas da aba Perfil antes e depois do gesto; a conferência no Galaxy A17 físico ainda está pendente.
- O scan OSV aponta `fxhash` e `ttf-parser` como dependências transitivas sem manutenção e sem versão corrigida publicada. Exceções temporárias, com validade até 4 de março de 2027, estão registradas em `osv-scanner.toml`; substituir ou remover essas dependências antes da distribuição.

## 2. Como o aplicativo funciona hoje

Os caminhos Kotlin desta seção são relativos a `app/src/main/java/com/example/`. O mapa combina rotas ativas, repositórios, testes e auditorias. A revisão é estática e os fluxos reais do portal ainda precisam de homologação.

| Área | Fluxo e fonte de referência |
| --- | --- |
| Inicialização e sessão | `MainActivity.kt` e `ui/AppNavigation.kt` montam navegação, sessão, preferências e carregamento local. `ui/LoginScreen.kt` usa WebView para credenciais e gov.br, com fluxo interativo próprio para gov.br. `network/SuapClient.kt` usa OkHttp com cookies do WebView; `network/SuapAuthRepository.kt` detecta expiração e centraliza documentos e operações. `util/CredentialStore.kt` cifra senhas via Keystore. Há modo demonstração. |
| Pipeline acadêmico | `sync/SyncCoordinator.kt` coordena login, leitura do boletim/horário e execução dos módulos. `ui/SuapViewModel.kt` concentra persistência e encadeamento de calendário, médias da turma, avisos e URLs de disciplinas. Algumas extrações permanecem no ViewModel, além de `util/SuapParser.kt`. |
| Painel, boletim e estatísticas | Dashboard agrupa atalhos, frequência e aulas do dia. Boletim apresenta etapas, notas, faltas, situação, favoritos e detalhes. `domain/AcademicCalculator.kt` e `StatisticsCalculator.kt` calculam médias, recuperação, prova final, frequência, projeções e XP. `SuapViewModel.kt` também coordena exportação de boletim e extração de médias da turma. |
| Horários e calendário | `ui/HorariosScreen.kt` usa horário semanal, diários e calendário; o ViewModel trata avaliações e contatos docentes, inclusive edição local de e-mail. O dashboard também consome a agenda. |
| Conteúdo e avisos | Assuntos seleciona disciplinas, Aulas exibe histórico e SubjectTopics lista materiais. `data/DisciplineContentRepository.kt`, `util/SuapParser.kt` e `data/MaterialOfflineCache.kt` cobrem carregamento/extração/cache. `ui/AvisosScreen.kt` mostra lista e detalhes; detalhes dependem de cache e leitura autenticada. WebView e PDF têm rotas próprias. |
| Refeitório e certificados | As telas `SigaaNativeLoginScreen.kt`, `SigaaNativeMarcarAlmocoScreen.kt` e `SigaaCertificadoNativeScreen.kt` usam a sessão SIGAA e WebView. O almoço extrai opções e aciona o fluxo do portal. O certificado extrai formulário JSF, estado e opções, com envio multipart e retorno institucional. |
| Justificativas e reposição | Rotas específicas permitem listar situações, abrir detalhes, enviar justificativa com anexo e solicitar reposição. Referências em `ui/JustificativaFaltaScreen.kt`, `SituacaoJustificativaScreen.kt`, `DetalhesJustificativaScreen.kt`, `ReposicaoAtividadeScreen.kt` e `SuapViewModel.kt`. |
| Rede acadêmica | `ui/FriendsManager.kt` usa Google/Firebase Auth e Firestore com `users`, `boletins`, `friends` e `requests`. A interface permite convites, QR, apelidos, cores, comparação de boletim compartilhado, troca de conta e exclusão. |
| Persistência | Room v9 usa `suap_database` com `subjects`, `academic_events` e `aulas_history`. A migração 8→9 mudou a chave de disciplinas. Preferências e caches complementam Room para calendário, horários, avaliações, contatos, avisos, detalhes, materiais e personalização. |
| Sistema Android | WorkManager busca boletim e avisos em segundo plano, condicionado às preferências. O agendamento usa intervalo de 24 h e janela flexível de 6 h. Receivers tratam lembretes, alarmes e reinício. O manifesto também integra notificações, câmera via scanner, FileProvider e ícones alternativos. |
| Preferências e suporte | Perfil, temas, fontes, barra de navegação, ícones, termos, diálogos de bateria, créditos e logs fazem parte da experiência. `ui/theme/`, `ui/ProfileScreen.kt` e `ui/LogsScreen.kt` são referências. |

### Contratos do legado a fixar em testes

- Parse de notas com vírgula e ponto, valores ausentes e escala conforme a origem. Médias anuais com pesos 2/2/3/3 e semestrais com duas etapas de mesmo peso. Aprovação por média 6, fórmula de prova final com pesos 6/4 e alvo 5, frequência de referência 75%. Comparar recuperação sobre etapas ausentes, arredondamento Kotlin (empates), projeções, prioridade do status do servidor e XP com casos de referência. Alterações de regra acadêmica exigem validação própria.
- Uma sincronização em primeiro plano por vez. Horários e Avisos usam cache ao entrar; refresh manual tem intervalo de 60 s. Registrar sucesso por módulo após persistência. Recuperação de sessão compartilhada e limitada. No worker, no máximo uma recuperação por senha por execução quando habilitada, retry somente para falhas transitórias, sem login silencioso via gov.br.
- Mesclagem de disciplinas mantém favorito, URLs e médias já conhecidas quando o payload não as traz. O DAO atual ignora lista vazia e remove ausentes de uma lista aceita. Na reescrita, autorizar substituição somente com cobertura e validade verificadas. Vincular correspondências por nome ao contexto correto para evitar colisões.
- `docs/SYNC-AUDIT.md` explica concorrência e caminhos históricos. `docs/UI-AUDIT.md` documenta componentes, temas e responsabilidades por tela. Verificar divergências com as rotas e chamadores do commit de referência.

## 3. Projeto técnico

| Camada proposta | Responsabilidade |
| --- | --- |
| `domain` | Modelos tipados de conta, período, disciplina, nota, ausência, evento e agenda; cálculos puros e testes com entradas determinísticas. |
| `application` | Casos de uso, máquinas de estado de sessão/sync e comandos das telas; portas tipadas para repositórios, efeitos de plataforma e eventos da UI. |
| `integrations` | Cliente SUAP, parsing HTML e integração SIGAA; adaptação de cookies, downloads e formulários. Avaliar `reqwest` e `scraper` no spike Android. |
| `storage` | SQLite com migrações transacionais e repositórios por conta/período; validar `rusqlite` e configuração do SQLite no spike. |
| `mobile` | Interface Makepad, roteador tipado, componentes, tradução de ações e estado. Adaptador Android isolado para APIs do sistema e para SDKs cuja integração precise ser nativa. |

A UI envia ações tipadas. O executor publica snapshots ou eventos de conclusão de volta à thread gráfica. Navegação usa chaves de entidades e preserva estado das abas, scroll e retorno. A UI mantém estados de carregamento inicial, vazio confirmado, conteúdo offline, atualização em andamento, sucesso parcial, falha e sessão expirada. A idade do cache fica visível quando houver conteúdo anterior.

### Direção de produto e experiência visual

- Usar o app antigo como referência visual reconhecível: saudação com contexto do campus, cards acadêmicos em composição Bento, cores institucionais azul/verde e navegação inferior em formato de cápsula. Melhorar hierarquia, respiro, tipografia, contraste, clareza dos textos e alvos de toque; não copiar telas pixel a pixel nem carregar limitações de legibilidade e densidade da versão anterior.
- Usar espaçamentos compactos consistentes com o app antigo (escala 4/8/12/16 dp), manter os cards principais visíveis sem preenchimento decorativo excessivo e preservar áreas de toque confortáveis na navegação e no login.
- Evitar cartões e títulos com aparência de template genérico: usar a assinatura SUAP/IFAL no cabeçalho, o selo `DEMO` enquanto os dados forem fictícios, verde/teal para a próxima aula, azul e verde para os indicadores acadêmicos e cores semânticas nos atalhos Boletim, Horários e Avisos. Preservar a navegação inferior flutuante em cápsula do app antigo; manter títulos de painel contidos e cartões baixos, sem um banner hero que empurre as tarefas para baixo.
- Priorizar as tarefas mais frequentes do estudante — acompanhar aulas do dia, consultar notas e frequência, ver avisos e atualizar os dados — com uma hierarquia clara e navegação previsível. O painel deve destacar o que exige atenção agora e oferecer acesso direto às áreas principais; informações secundárias aparecem quando forem necessárias.
- Usar composição, tipografia, cores, ícones, espaçamento e componentes consistentes. Centralizar tokens Makepad e preservar a paleta institucional de forma acessível, com suporte claro/escuro. Priorizar contraste, legibilidade, hierarquia simples e estados reconhecíveis. Animações devem orientar a interação sem atrasar a resposta nem competir com o conteúdo.
- Projetar primeiro para uso em celular: ações frequentes alcançáveis com uma mão, alvos de toque confortáveis, navegação que respeita o botão/gesto Voltar, áreas seguras e comportamento correto com teclado, recortes e diferentes tamanhos de tela. Aplicar divulgação progressiva para que telas densas, como boletim e estatísticas, continuem fáceis de percorrer.
- Toda página com conteúdo maior que a área visível deve aceitar gesto vertical de arrastar em qualquer parte do conteúdo, inclusive sobre cartões. O conteúdo deve acompanhar o dedo nos dois sentidos, alcançar o início e o fim sem travar e manter a navegação inferior fixa. Ao trocar de aba e retornar, a posição de rolagem de cada aba deve ser preservada.
- No painel, aplicar divulgação progressiva ao acesso: manter o convite de conexão visível e abrir matrícula, senha e alternativas oficiais somente após “Entrar”. O resumo demonstrativo e os atalhos devem permanecer abaixo do convite, com textos curtos que não ultrapassem a largura do celular. O estado `DEMO` precisa continuar evidente, sem sugerir que os dados de exemplo são reais.
- Apresentar primeiro a aula seguinte e os indicadores acadêmicos úteis, como média e disciplinas; não inventar frequência ou situação para preencher o layout. Os cards e atalhos devem encaminhar às áreas existentes e manter a navegação inferior no estilo familiar do app anterior.
- Manter campos de login, botões e cartões com fundos e texto legíveis em tema claro, estados de foco/pressionado visíveis e alvos confortáveis. O formulário expandido deve funcionar sem deslocar a navegação fixa; o teclado não pode esconder o botão de entrada ou a alternativa de autenticação no site oficial.
- Usar capturas do emulador para validar o painel inicial, os dois acessos ao formulário de login, a abertura do login oficial, a rolagem e cada aba, incluindo Perfil. Na aba Perfil, conferir rolagem, privacidade da matrícula, hierarquia acadêmica e indicações explícitas de funções ainda não migradas. O smoke test precisa confirmar que o formulário difere da tela inicial, que o controle de privacidade altera o estado visível e que Entrar no Perfil retorna ao mesmo formulário do painel, além de conferir a barra do login oficial. Conferir texto sem corte em largura de 320 dp e fontes ampliadas antes do aceite visual; a captura de CI é evidência de layout/renderização, não substitui teste de usabilidade ou de acessibilidade em aparelho.
- Tratar rapidez como parte da experiência. Abrir conteúdo local sem aguardar rede, mostrar feedback imediato em cada ação, manter rolagem e transições fluidas e executar rede, parsing e persistência fora da thread gráfica. Usar carregamento, vazio, offline, atualização e erro com estados visuais claros; nunca substituir silenciosamente o último conteúdo válido por uma tela vazia após falha.
- Validar os protótipos com tarefas reais de estudantes e critérios de usabilidade, acessibilidade e desempenho. Como referência inicial, as áreas principais devem estar acessíveis em até dois toques a partir do painel; confirmar esse fluxo em teste de uso. Medir abertura a frio, abertura do cache e resposta a interações em aparelho de referência e definir orçamentos de desempenho na fase 0.
- Preservar os fluxos, dados e regras institucionais documentados neste PRD, permitindo nova arquitetura de informação, navegação e apresentação. Manter a familiaridade pela linguagem visual e pelos padrões de uso, sem reproduzir as telas antigas literalmente.

A fronteira Android deve cobrir lifecycle e morte do processo, Keystore, WebView ou fluxo autenticado do sistema, WorkManager, alarmes, permissões, seleção de anexos, câmera/QR, visualização/compartilhamento de PDF, links, lançador e SDK Google/Firebase. Cada adaptador expõe mensagens pequenas e tipadas. WebView fica restrita ao conteúdo institucional e à autenticação que a exigir; as telas de produto usam Makepad. A camada mobile também adapta gestos verticais de toque para os eventos de rolagem consumidos pelos componentes Makepad, sem deslocar a navegação inferior.

### Sessão, sincronização e escrita institucional

1. Abra o cache da conta ativa e mostre quando foi atualizado. Um coordenador inicia a autenticação inicial ou verifica a sessão quando houver operação protegida.
2. Valide a sessão pela resposta protegida. Isole cookies por serviço, confira origens de navegação e trate senha inválida, verificação interativa e mudança de HTML como estados distintos. Use armazenamento seguro para credenciais opcionais e reautenticação assistida quando precisar.
3. Limite requisições concorrentes de documentos a duas como referência inicial. Uma geração de conta/sessão protege leituras e commits contra logout e troca de conta. Sincronização manual, worker e carregamento de detalhes compartilham a política de concorrência e recuperação.
4. Cada módulo valida, persiste em transação, registra timestamp de sucesso e publica estado. Erro de rede, sessão ou layout preserva os dados locais. O worker compara estados persistidos e deduplica notificações de notas/avisos; o primeiro snapshot vira baseline.
5. Para almoço, certificado, justificativa e reposição, modele revisão, confirmação, envio, êxito, rejeição e resultado incerto. Valide anexo, origem e campos exigidos pelo formulário, envie em streaming quando possível e confira a resposta do portal. Timeout após envio exige consulta de status ou confirmação explícita antes de tentar outra vez.

### Dados e atualização do APK

- Separe chaves por serviço, conta e contexto acadêmico. Normalize IDs, URL e datas na entrada. Armazene revisões de schema, idade do cache e estado local explícito. Preserve edição de contato, favoritos, personalização e preferências de lembretes.
- Proponha um importador Android unidirecional e idempotente de Room 8/9 e preferências utilizadas, com mapeamento revisado a partir dos esquemas exportados e inventário de chaves. Importe para armazenamento novo em transação, valide contagens e amostras por conta, marque conclusão só ao final e mantenha fontes legadas até aceite. Em falha, preserve a instalação legada e o cache de origem. Sessão/segredos usam reautenticação ou migração segura comprovada; prefira reautenticar se a sessão antiga não puder ser reutilizada.
- Preserve o application ID `com.aistudio.suap.xkcdz` e a assinatura compatível para atualização. Use ID separado nos APKs de desenvolvimento. A validação de corte usa instalação da versão anterior mais atualização por cima e versionCode crescente. Em reversão de distribuição, publique build compatível com versionCode maior e valide que dados legados continuam legíveis e as preferências essenciais estão reconciliadas.
- Logout e mudança de conta cancelam trabalho pendente, limpam credenciais/cookies e impedem exibição cruzada. O modo demonstração usa armazenamento isolado, dados fictícios e nenhuma operação remota.

## 4. Entregas por fase

| Fase | Escopo e dependências | Critério de saída |
| --- | --- | --- |
| 0. Viabilidade mobile | Fixar revisão do Makepad, toolchain Rust, SDK/NDK, ABI e procedimento de build. Criar protótipo visual original e validar hierarquia e navegação com estudantes. Prototipar tela e ação Makepad, teclado, TalkBack, lifecycle, JNI, WebView/cookies, arquivos, tarefas, permissões e SQLite. Usar aparelhos Android e medir o legado para estabelecer orçamento de desempenho. | Build repetível no CI, APK instalado em ARM64, cenário de API 24 validado ou retomado como decisão de produto. Identificar lacunas de acessibilidade e cookies antes de ampliar o escopo; registrar direção visual, fluxos principais e orçamentos iniciais de desempenho. |
| 1. Núcleo e fatia vertical | Domínio, parsers, armazenamento, coordenador, interface de login/demonstração, painel e boletim. Fixtures locais antes do login real. Validar gov.br e sessão nativa no Android. | Aluno entra, vê boletim, atualiza, reinicia offline e volta a consultar. Golden tests de cálculos, falha parcial, sessão e isolamento passam. |
| 2. Consulta acadêmica | Com base na fase 1, entregar Horários, calendário, avaliações, professores, Avisos e detalhes, Assuntos/Aulas/materiais, estatísticas, PDFs e exportação. | Matriz de telas e estados preenchida. Entrada em Horários/Avisos faz zero requisições de documentos. Conteúdo salvo continua acessível após falha parcial. |
| 3. Serviços e integrações mobile | Entregar SIGAA, almoço, certificado, justificativas, reposição, lembretes e sync de fundo. Completar permissões, câmera/QR, gerenciamento de arquivos, temas, fontes e ajustes de perfil/navegação/ícones. | Operações confirmadas uma vez, com status reconciliado. Fluxos de anexos, câmera, notificações e reboot aprovados em aparelho. |
| 4. Rede acadêmica | Integrar Google/Firebase, convites, QR, amizade, perfil, foto opcional, boletim compartilhado, revogação e exclusão. Testar regras antes de dirigir a versão nova ao projeto utilizado pelo app. | Emulador ou ambiente de teste comprova permissões para dono, amigos aceitos e terceiros; alterações de consentimento e exclusão validadas. |
| 5. Migração e distribuição | Concluir importação, compatibilidade de assinatura, testes de instalação e atualização, acessibilidade, desempenho, créditos e diagnósticos. Liberar primeiro a um grupo de teste e ensaiar reversão. | Critérios de aceite aprovados, atualização offline comprovada, logs higienizados e regressões de severidade alta resolvidas. |

### Caminho crítico da implementação

1. **Diagnosticar e validar a prévia instalada.** A incompatibilidade entre o host Java e o runtime Rust do Makepad foi corrigida, e o smoke test no emulador confirmou instalação e abertura da interface. Reinstalar o APK corrigido no Galaxy A17 e registrar abertura a frio, navegação inferior, gesto de rolagem, entrada no Boletim e retorno pelo gesto/botão Voltar. Esta verificação valida somente a prévia com dados de demonstração.
2. **Ligar o SQLite ao ciclo de vida Android.** Resolver o diretório privado do app por um adaptador pequeno, abrir o banco fora da thread gráfica, carregar o snapshot da conta ativa antes de renderizar o estado offline e fechar/reabrir com segurança após pausa ou morte do processo.
3. **Comprovar persistência offline.** Gravar um boletim de fixture, encerrar o processo, reiniciar em modo avião e comparar valores, favoritos, período e timestamp. Repetir com duas contas, schema anterior, transação interrompida e cache vazio; nenhuma falha deve substituir silenciosamente o snapshot válido.
4. **Adicionar uma sessão institucional real.** Homologar primeiro o fluxo de autenticação e cookies em conta de teste autorizada. Manter a demonstração isolada, modelar sessão expirada e verificação interativa e não armazenar segredos em logs ou fixtures.
5. **Portar por módulos e fechar a migração.** Integrar boletim real antes de horários e avisos; depois avançar pelas fases 2–5 na ordem da tabela. Não iniciar distribuição até que a matriz de rotas, dados legados, assinatura, atualização e reversão estejam verificadas.

**Gate atual:** A compilação Android ARM64, os testes Rust e o smoke test #133 passaram. A captura confirmou o painel e as cinco abas, rolagem do Perfil, estado de privacidade, ambos os acessos ao login, abertura da WebView e retorno ao app. Esta evidência cobre o emulador Android 15/API 35 com páginas de 16 KB e tradução ARM64; não substitui homologação física no Galaxy A17 Android 17. A integração da persistência Android também continua pendente.

## 5. Aceite e verificação

- **Domínio e parsing.** Portar casos de `AcademicCalculatorTest.kt`, `StatisticsCalculatorTest.kt` e `SuapParserTest.kt`. Reutilizar fixtures sanitizadas de boletim, aulas, horários e avisos e incluir layout alterado, login disfarçado de página de dados, documentos vazios, categorias desconhecidas e contextos anual e semestral.
- **Sessão e banco.** Com servidor simulado, provar renovação única, separação SUAP/SIGAA, redirecionamento recusado quando indevido, cache recuperado após interrupção, timestamps por módulo, logout durante sync e prevenção de commits atrasados. Derivar casos dos testes Kotlin de coordenação, autenticação, worker, migração e transações.
- **Interface mobile e rolagem.** Testar modo avião, teclado aberto, botão/gesto Voltar, fontes ampliadas, TalkBack, temas claro/escuro, tamanhos de tela e retomada depois de matar o processo. Em todas as páginas cujo conteúdo exceda a tela, arrastar para cima e para baixo deve mover o conteúdo, inclusive quando o gesto começa sobre um cartão; a navegação inferior fica fixa e continua respondendo após o gesto. A troca de abas deve preservar a posição de rolagem. O smoke test Android do CI deve comparar capturas antes e depois de um gesto em uma página longa, como Perfil, e falhar se a área do conteúdo não mudar; páginas que caibam no viewport não precisam rolar. Repetir a validação em aparelho físico Galaxy A17 com Android 17 antes de considerar esse modelo homologado. Validar com estudantes que as tarefas mais comuns são fáceis de descobrir e que a interface parece familiar à linha SUAP/IFAL, com leitura e navegação claramente melhores que as telas antigas. Cada rota ativa deve corresponder a fluxo portado ou ter decisão registrada antes do corte. Gráficos devem ter representação textual acessível.
- **Integrações.** Testar permissões concedidas e negadas, PDF e anexos válidos/inválidos, notificações desligadas, reinício e modos de economia de bateria. Homologar com contas autorizadas os fluxos de sessão e as operações institucionais em ambiente apropriado, com confirmação visível. WorkManager opera sujeito às janelas do Android.
- **Privacidade.** Dados acadêmicos ficam no dispositivo até ação de compartilhamento social explícita. Exercitar revogação, troca de conta e exclusão. Buscar credenciais, identificadores e conteúdo de documentos nos artefatos de teste, logs e relatórios de erro. Registrar contagens, latência e categorias de erro sem payload.
- **Métricas de saída.** Zero GETs de documentos na entrada passiva de Horários e Avisos; uma única recuperação concorrente por geração no fluxo de teste; zero duplicações nas submissões e notificações simuladas; zero perdas de favoritos/preferências migradas nas fixtures; paridade dos fluxos mapeados. Medir p50/p95 da abertura a frio, tempo até cache e uso de memória em aparelho de referência, com orçamento aprovado após medir o legado.

## 6. Decisões e riscos de implementação

| Risco ou decisão | Validação necessária |
| --- | --- |
| API Android, ABI e toolchain do Makepad | Confirmar API 24 e arquiteturas usando a revisão fixada e o APK de teste. Compatibilidade inferior à atual exige decisão explícita antes do corte. |
| Host Linux ARM para `cargo-makepad` | O instalador atual de toolchain Makepad encerra com panic no host Linux ARM por não reconhecer essa arquitetura. Manter o build no runner Linux x64 produzindo alvo APK ARM64; revisar esta decisão quando o Makepad oferecer suporte de host ARM. |
| API mínima do Makepad no Android | O smoke build ARM64 atual precisa de API 29 porque o link nativo inclui `libamidi`, indisponível no alvo API 26 padrão do empacotador. O APK do CI usa API 29 apenas para validar a compilação. Antes do corte, investigar uma integração sem MIDI ou outra solução compatível e provar API 24; não elevar a API mínima de distribuição sem decisão de produto. |
| Login gov.br e continuidade dos cookies | Provar o fluxo interativo e a leitura autorizada após retomada/morte do processo. Documentar limitações do portal e selecionar WebView ou fluxo do sistema conforme homologação. |
| Mudança de HTML/JSF | Manter fixtures sanitizadas e detecção de contrato. Tratar mudança de layout como falha de módulo, com cache disponível e rota institucional quando aplicável. |
| Regras Firebase em produção | Confirmar regras implantadas e propriedade do projeto. Cobrir acesso e exclusão no emulador antes de ativar compartilhamento. |
| Migração de instalação e reversão | Conferir identidade e assinatura, armazenamento de preferências, dados de contas existentes e comportamento do downgrade/reversão em faixa fechada. |
| Acessibilidade, tarefas e consumo | Provar TalkBack e teclado cedo. Definir orçamento a partir de medições em aparelho e validar lembretes, restrições de bateria e vida útil do processo. |

A implementação começa pela fase 0. O aceite final depende de sessão real homologada, recursos do Android verificados em dispositivo e atualização de uma instalação legada com seus dados preservados.

## 7. Lacunas e decisões para fechar antes da distribuição

O plano descreve fluxos, arquitetura, fases e riscos, mas ainda faltam decisões que impedem declarar uma versão pronta para substituir o aplicativo existente.

| Tema | O que já está definido | O que falta para fechar o aceite | Bloqueia |
| --- | --- | --- | --- |
| Prioridade e paridade de rotas | O legado e as áreas por fase estão mapeados. | Classificar cada rota ativa como obrigatória para a primeira substituição, posterior ou descontinuada; registrar justificativa e critério por rota. “Paridade” precisa apontar para essa matriz aprovada. | Sim, corte |
| Matriz de aparelhos | CI testa APK ARM64 em emulador Android 15/API 35, 16 KB, com tradução ARM64; o renderer exige OpenGL ES 3. A meta histórica é API 24, enquanto o empacotamento atual tem dependência de API 29. | Aprovar API mínima, ABIs e requisito gráfico suportados; testar no A17 físico com Android 17 e no menor Android/API que será suportado, além de um aparelho de recursos modestos. Publicar matriz de compatibilidade e limitações. | Sim, lançamento |
| Identidade e assinatura | A PRD exige preservar o application ID e a assinatura para atualização. O APK de teste usa `org.ifal.suapmobile.prototype`, separado do legado. | Confirmar acesso à chave de assinatura de produção, application ID e política de versionCode; validar atualização assinada sobre uma instalação real, preservação de dados e plano de reversão. | Sim, atualização |
| Acessibilidade | TalkBack, fontes ampliadas, teclado e gráficos acessíveis aparecem nos testes. | Definir critérios mensuráveis: alvos de toque de pelo menos 48 dp, contraste WCAG AA, nomes/estados para TalkBack, ordem de foco, escala de texto ampliada sem corte e navegação por teclado onde aplicável. | Sim, corte |
| Desempenho | A PRD pede medições e orçamentos baseados em aparelho de referência. | Medir o legado e fixar limites p95 para abertura a frio, conteúdo em cache e resposta a toque, além de limite de memória, antes de ampliar o escopo; repetir em aparelho de referência e modesto. | Sim, lançamento |
| Diagnóstico local | O app grava diagnósticos em `Documents/SUAP` e a PRD proíbe segredos e payloads nos registros. | Definir limite por arquivo, rotação e retenção, limpeza pelo usuário e compartilhamento somente após ação explícita. Confirmar que não há envio automático e testar ausência de credenciais, notas, cookies e dados identificáveis. | Sim, privacidade |
| Distribuição e suporte | A entrega interna publica APK por artefato do GitHub; a fase 5 prevê grupo de teste e ensaio de reversão. | Escolher o canal de distribuição, política de atualização e suporte, responsável pela chave, política de privacidade e processo de rollout/rollback para usuários. | Sim, lançamento |

### Próximos fechamentos

1. Aprovar matriz de rotas P0/P1 e compatibilidade Android/API/GPU/ABI.
2. Validar no Galaxy A17 físico a inicialização, navegação, rolagem, Voltar e retomada; adicionar aparelhos de menor capacidade à matriz.
3. Ligar o SQLite ao ciclo de vida Android e concluir migração/recuperação offline antes de declarar paridade.
4. Fixar critérios de acessibilidade e desempenho usando resultados medidos, e executar esses critérios no CI ou em uma checklist reproduzível de dispositivo.
5. Confirmar assinatura, identidade, canal de distribuição e política de diagnóstico antes de criar uma versão de atualização para usuários existentes.

Enquanto esses pontos estiverem abertos, os APKs produzidos pelo CI são builds de teste da prévia; não representam compatibilidade universal nem uma atualização pronta para instalação sobre a versão legada.

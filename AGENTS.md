# Assistente Acadêmico IFAL — instruções do repositório

## Objetivo e escopo

- Reescreva o aplicativo mobile em Rust, com telas próprias em Makepad. Trabalhe primeiro no Android, plataforma do produto atual. Mantenha o núcleo portável para uma avaliação futura de iOS.
- Use o aplicativo Kotlin/Compose como referência funcional durante a migração. Mantenha o build legado utilizável até a aprovação do corte. Consulte [o PRD](docs/PRD-RUST-MAKEPAD.md) para escopo, ordem, critérios e decisões pendentes.
- Siga os fluxos ativos a partir de `MainActivity.kt`, `ui/AppNavigation.kt` e `ui/navigation/NavRoutes.kt`, sob `app/src/main/java/com/example/`. Confirme os chamadores de cada classe antes de portar código duplicado ou histórico.

## Arquitetura e comportamento

- Organize o Rust em domínio puro, integrações SUAP/SIGAA, armazenamento, casos de uso e UI Makepad. O domínio fica livre de widgets, HTTP, JNI e SQLite. Use fronteiras tipadas para as APIs do sistema.
- Faça a UI observar estado e enviar ações. Execute rede, parsing e disco fora da thread gráfica. Use adaptadores Android pequenos para integração com WebView/autenticação, armazenamento seguro, tarefas, notificações, arquivos, câmera e serviços Google.
- Leia o cache primeiro. Abrir Horários e Avisos no fluxo normal lê o estado existente. Atualizações passam pelo coordenador, com deduplicação, limite de concorrência, estado/timestamp por módulo e falhas parciais.
- Valide o documento antes de persistir. Diferencie vazio explícito, dados válidos, sessão expirada e HTML incompatível. Preserve a última versão válida após falhas, favoritos na mesclagem e escopo por conta e período. Proteja commits contra respostas de uma sessão encerrada.
- Separe SUAP, SIGAA e Google. Use validação de origem HTTPS em navegação, redirecionamentos, cookies, anexos e ações. Guarde credenciais opcionais no armazenamento seguro do sistema e mantenha senhas, cookies, tokens, matrículas e documentos fora de logs e fixtures. Mantenha gov.br e verificações em fluxo interativo.
- Exija confirmação para ações institucionais. Após timeout de uma operação com efeitos, consulte o status antes de oferecer novo envio. Preserve o isolamento de demonstração e o controle de compartilhamento social.
- Refaça a interface mobile em pt-BR com identidade SUAP/IFAL reconhecível, aproveitando a paleta institucional azul e verde e os termos familiares do app antigo. Melhore substancialmente hierarquia, legibilidade, espaçamento, navegação e velocidade percebida; redesenhe as telas e componentes em Makepad, sem copiá-los pixel a pixel. Preserve fluxos e regras funcionais documentados no PRD. Centralize tokens, estados, tipografia e componentes. Valide áreas seguras, teclado, retorno do Android, fonte ampliada, contraste, TalkBack e usabilidade em aparelho.

## Trabalho e verificação

- Implemente por fatias verticais, com exemplos sanitizados e resultados esperados derivados do legado. Compare cálculos, normalização, estados de sessão, mesclagem e navegação. Use servidores simulados para automação e contas autorizadas para homologação manual.
- Após introduzir o workspace Rust, rode `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings` e `cargo test --locked --workspace` nos membros compatíveis com o host. Compile o pacote Android no job com SDK/NDK fixados, valide a compatibilidade de 16 KB do ELF/RELRO e abra o APK em um emulador Android de 16 KB. Se alterar o legado, execute as verificações pertinentes descritas em `COMO_COMPILAR.md`.
- O renderer Android atual usa OpenGL ES 3: declare GLES 3 no manifest e escolha EGL configs com `EGL_OPENGL_ES3_BIT_KHR`; valide a inicialização em um aparelho com GPU real quando houver relato de tela preta, pois SwiftShader no emulador não reproduz todos os drivers.
- Logs Android automáticos devem se limitar a inicialização, renderer e panics sanitizados. Nunca grave senhas, cookies, tokens, notas, matrículas ou corpos de rede. Salve em `Documents/SUAP` sem permissões amplas e teste a criação do arquivo no emulador.
- Teste atualização de uma instalação legada assinada de forma compatível, incluindo migração repetida e abertura offline, antes de substituir o APK distribuído. Preserve identificadores de distribuição e assinatura no corte. Use o ambiente de testes para validar rollback e efeitos remotos.

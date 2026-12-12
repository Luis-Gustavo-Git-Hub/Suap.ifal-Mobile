# Diagnóstico Android

O app cria um arquivo novo a cada inicialização para ajudar a investigar telas pretas e falhas de abertura.

No Android 10 ou mais recente, abra **Meus Arquivos → Armazenamento interno → Documentos → SUAP**. O nome começa com `suap-mobile-diagnostics-`. Cada execução registra a versão do Android, Activity/superfície, EGL e renderizador, limitada a 512 KB.

Também registra o fluxo de login sem segredos: estado do Perfil e do Keystore, rolagem, GET da página de login, método, status, rota pedida e rota final, tempo da resposta, token CSRF encontrado ou ausente, POST, resultado classificado, fallback manual para verificação, leitura do perfil e parsing do boletim. A WebView SIGAA registra abertura, rotas oficiais sanitizadas, conclusão e destruição, sem URL completa ou dados da conta. Falhas de transporte indicam método, categoria segura do erro e tempo. Rotas usam rótulos genéricos.

O arquivo não inclui matrícula, senha, CSRF, cookies, cabeçalhos, HTML, parâmetros de URL nem dados acadêmicos. O arquivo permanece no dispositivo e não é enviado automaticamente. Para erro de shader, grava a mensagem do driver sem código-fonte. Se Documentos não estiver disponível, consulte a pasta privada indicada no documento.

Os dois diagnósticos enviados em 12/12/2026 registram apenas inicialização, superfície, EGL e compilação de shaders. Eles não têm eventos de Perfil, Keystore ou `login_http_*`; logo, o SUAP não recebeu uma tentativa de login nesses registros.

O app não pede permissão ampla de arquivos. Se o Android não permitir gravar em Documentos, o arquivo fica no armazenamento específico do app, normalmente em `Android/data/org.ifal.suapmobile.prototype/files/Documents/SUAP` (ou no armazenamento interno do app se o Android não disponibilizar armazenamento externo).

Os logs não incluem senhas, cookies, tokens, notas, matrículas ou corpos de requisições. Para investigar uma tela preta, abra o arquivo mais recente e envie o conteúdo pelo canal de suporte privado.

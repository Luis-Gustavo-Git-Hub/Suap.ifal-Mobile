# Diagnóstico Android

O app cria um arquivo novo a cada inicialização para ajudar a investigar telas pretas e falhas de abertura.

No Android 10 ou mais recente, abra **Meus Arquivos → Armazenamento interno → Documentos → SUAP**. O nome começa com `suap-mobile-diagnostics-`. O arquivo registra a versão do Android, etapas da Activity/surface, progresso do EGL, conclusão da compilação dos shaders e mensagens do compilador OpenGL ES quando falham. Para falhas de shader, grava apenas a mensagem do driver, sem incluir o código-fonte do shader. O tamanho é limitado a 512 KB por execução.

O app não pede permissão ampla de arquivos. Se o Android não permitir gravar em Documentos, o arquivo fica no armazenamento específico do app, normalmente em `Android/data/org.ifal.suapmobile.prototype/files/Documents/SUAP` (ou no armazenamento interno do app se o Android não disponibilizar armazenamento externo).

Os logs não incluem senhas, cookies, tokens, notas, matrículas ou corpos de requisições. Para investigar uma tela preta, abra o arquivo mais recente e envie o conteúdo pelo canal de suporte privado.

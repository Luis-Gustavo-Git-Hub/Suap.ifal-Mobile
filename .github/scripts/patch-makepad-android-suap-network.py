#!/usr/bin/env python3
"""Patch Makepad Android with safe SUAP HTTP and interactive WebView adapters."""

import sys
from pathlib import Path


def replace_once(source, old, new, description):
    count = source.count(old)
    if count != 1:
        raise ValueError(f"expected one {description} insertion point, found {count}")
    return source.replace(old, new, 1)


def replace_method(source, signature, end_signature, replacement, description):
    if source.count(signature) != 1:
        raise ValueError(f"expected one {description} method")
    start = source.index(signature)
    end = source.index(end_signature, start)
    return source[:start] + replacement + "\n\n    " + source[end:]


def patch_activity(root):
    path = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
    source = path.read_text(encoding="utf-8")
    source = replace_once(
        source,
        "import android.widget.LinearLayout;\n",
        "import android.widget.LinearLayout;\n"
        "import android.graphics.pdf.PdfDocument;\n"
        "import android.net.Uri;\n"
        "import android.content.ContentValues;\n"
        "import android.content.Intent;\n"
        "import android.os.Environment;\n"
        "import android.provider.MediaStore;\n"
        "import android.view.Gravity;\n"
        "import android.view.ViewGroup;\n"
        "import android.webkit.CookieManager;\n"
        "import android.webkit.ConsoleMessage;\n"
        "import android.webkit.WebResourceRequest;\n"
        "import android.webkit.WebSettings;\n"
        "import android.webkit.WebChromeClient;\n"
        "import android.webkit.WebView;\n"
        "import android.webkit.WebViewClient;\n"
        "import android.widget.Button;\n"
        "import android.widget.FrameLayout;\n"
        "import android.widget.TextView;\n"
        "import android.security.keystore.KeyGenParameterSpec;\n"
        "import android.security.keystore.KeyProperties;\n"
        "import android.system.Os;\n"
        "import java.io.FileInputStream;\n"
        "import java.io.OutputStream;\n"
        "import java.net.URL;\n"
        "import java.nio.ByteBuffer;\n"
        "import java.nio.charset.StandardCharsets;\n"
        "import java.security.KeyStore;\n"
        "import java.util.Arrays;\n"
        "import javax.crypto.Cipher;\n"
        "import javax.crypto.KeyGenerator;\n"
        "import javax.crypto.SecretKey;\n"
        "import javax.crypto.spec.GCMParameterSpec;\n",
        "native SUAP WebView imports",
    )
    source = replace_once(
        source,
        "    private MakepadSurface view;\n",
        "    private MakepadSurface view;\n"
        "    private FrameLayout activityRoot;\n"
        "    private WebView suapLoginWebView;\n"
        "    private View suapLoginOverlay;\n"
        "    private boolean suapLoginAuthenticated;\n"
        "    private boolean suapLoginCredentialsProvided;\n"
        "    private boolean suapLoginSubmitStarted;\n"
        "    private boolean suapLoginRejected;\n"
        "    private boolean suapLoginBulletinRequested;\n"
        "    private boolean suapLoginCaptchaReported;\n"
        "    private String suapLoginUsername;\n"
        "    private String suapLoginLastProbeResult;\n"
        "    private long suapLoginRequestId;\n"
        "    private long suapLoginMetadataId;\n"
        "    private WebView sigaaLoginWebView;\n"
        "    private View sigaaLoginOverlay;\n"
        "    private boolean sigaaLoginAuthenticated;\n"
        "    private boolean sigaaLoginRejected;\n"
        "    private boolean sigaaLoginCredentialsProvided;\n"
        "    private boolean sigaaLoginSubmitStarted;\n"
        "    private String sigaaLoginUsername;\n"
        "    private String sigaaLoginPassword;\n"
        "    private long sigaaLoginRequestId;\n"
        "    private long sigaaLoginMetadataId;\n"
        "    private boolean sigaaMealFlow;\n"
        "    private boolean sigaaMealConfirm;\n"
        "    private boolean sigaaMealSubmitStarted;\n"
        "    private boolean sigaaMealRequestFinished;\n"
        "    private String sigaaMealUpdatesJson;\n",
        "native SUAP WebView state",
    )
    source = replace_once(
        source,
        "        ResizingLayout layout = new ResizingLayout(this);\n"
        "        layout.addView(view);\n"
        "        setContentView(layout);",
        "        ResizingLayout layout = new ResizingLayout(this);\n"
        "        layout.addView(view);\n"
        "        activityRoot = new FrameLayout(this);\n"
        "        activityRoot.addView(layout, new FrameLayout.LayoutParams(\n"
        "            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));\n"
        "        setContentView(activityRoot);",
        "overlay-capable Makepad activity root",
    )

    request_method = r'''public void requestHttp(long id, long metadataId, String url, String method, String headers, byte[] body) {
        if (url != null && url.startsWith("suap-native://diagnostic/")) {
            String stage = url.substring("suap-native://diagnostic/".length());
            if (isAllowedSuapDiagnosticStage(stage)) {
                appendDiagnostic("SUAP_AUTH: stage=" + stage);
            } else {
                appendDiagnostic("SUAP_AUTH: stage=diagnostic_event_rejected");
            }
            MakepadNative.onHttpResponse(id, metadataId, 204, "", new byte[0]);
            return;
        }
        if ("suap-native://storage/path".equals(url)) {
            CompletableFuture.supplyAsync(() -> {
                File databaseFile = getDatabasePath("suap-mobile-cache.sqlite");
                File databaseDirectory = databaseFile.getParentFile();
                if (databaseDirectory == null || (!databaseDirectory.exists() && !databaseDirectory.mkdirs())) {
                    throw new IllegalStateException("private database directory unavailable");
                }
                return databaseFile.getAbsolutePath().getBytes(StandardCharsets.UTF_8);
            }).thenAccept(path -> runOnUiThread(() -> {
                MakepadNative.onHttpResponse(id, metadataId, 200, "", path);
                Arrays.fill(path, (byte) 0);
            })).exceptionally(error -> {
                runOnUiThread(() -> MakepadNative.onHttpRequestError(id, metadataId, "private database unavailable"));
                return null;
            });
            return;
        }
        if (url != null && url.startsWith("suap-native://credentials/")) {
            handleSuapCredentialsRequest(id, metadataId, url, body);
            return;
        }
        if (url != null && url.startsWith("sigaa-native://credentials/")) {
            handleSigaaCredentialsRequest(id, metadataId, url, body);
            return;
        }
        if ("sigaa-native://open-meals".equals(url)) {
            openSigaaMealsWebView(id, metadataId, body, false);
            return;
        }
        if ("sigaa-native://confirm-meals".equals(url)) {
            openSigaaMealsWebView(id, metadataId, body, true);
            return;
        }
        if ("suap-native://documents/download".equals(url)) {
            handleSuapDocumentDownloadRequest(id, metadataId, body);
            return;
        }
        if ("suap-native://documents/export-bulletin".equals(url)) {
            handleSuapBulletinExportRequest(id, metadataId, body);
            return;
        }
        if ("suap-native://open-login".equals(url)) {
            openSuapLoginWebView(id, metadataId, body);
            return;
        }
        if ("sigaa-native://open-login".equals(url)) {
            openSigaaLoginWebView(id, metadataId, body);
            return;
        }
        boolean logSuapRequest = isSuapDiagnosticRequest(url, headers);
        long startedAt = android.os.SystemClock.elapsedRealtime();
        try {
            MakepadNetwork network = new MakepadNetwork();
            CompletableFuture<HttpResponse> future = network.performHttpRequest(url, method, headers, body);
            future.thenAccept(response -> {
                runOnUiThread(() -> {
                    if (logSuapRequest) {
                        long elapsed = android.os.SystemClock.elapsedRealtime() - startedAt;
                        String safeMethod = "POST".equalsIgnoreCase(method) ? "POST" : "GET";
                        appendDiagnostic("SUAP_AUTH: stage=http_complete route=" + safeSuapRoute(url)
                            + " final_route=" + safeSuapResponseRoute(response.getHeaders())
                            + " method=" + safeMethod + " status=" + response.getStatusCode()
                            + " elapsed_ms=" + elapsed);
                    }
                    MakepadNative.onHttpResponse(
                        id, metadataId, response.getStatusCode(), response.getHeaders(), response.getBody());
                });
            }).exceptionally(error -> {
                Throwable cause = rootCause(error);
                if (logSuapRequest) {
                    long elapsed = android.os.SystemClock.elapsedRealtime() - startedAt;
                    String safeMethod = "POST".equalsIgnoreCase(method) ? "POST" : "GET";
                    appendDiagnostic("SUAP_AUTH: stage=http_failed route=" + safeSuapRoute(url)
                        + " method=" + safeMethod + " error_type=" + safeSuapErrorType(cause)
                        + " elapsed_ms=" + elapsed);
                }
                String safeMessage = logSuapRequest ? "SUAP request failed" : error.toString();
                runOnUiThread(() -> MakepadNative.onHttpRequestError(id, metadataId, safeMessage));
                return null;
            });
        } catch (Exception error) {
            if (logSuapRequest) {
                long elapsed = android.os.SystemClock.elapsedRealtime() - startedAt;
                String safeMethod = "POST".equalsIgnoreCase(method) ? "POST" : "GET";
                appendDiagnostic("SUAP_AUTH: stage=http_failed route=" + safeSuapRoute(url)
                    + " method=" + safeMethod + " error_type=" + safeSuapErrorType(error)
                    + " elapsed_ms=" + elapsed);
            }
            String safeMessage = logSuapRequest ? "SUAP request failed" : error.toString();
            MakepadNative.onHttpRequestError(id, metadataId, safeMessage);
        }
    }

    private void handleSuapDocumentDownloadRequest(long id, long metadataId, byte[] requestBody) {
        byte[] copiedBody = requestBody == null ? new byte[0] : requestBody.clone();
        if (requestBody != null) {
            Arrays.fill(requestBody, (byte) 0);
        }
        CompletableFuture.supplyAsync(() -> {
            byte[] fileBytes = null;
            Uri savedUri = null;
            try {
                int separator = -1;
                for (int index = 0; index < copiedBody.length; index++) {
                    if (copiedBody[index] == 0) {
                        separator = index;
                        break;
                    }
                }
                if (separator <= 0 || separator == copiedBody.length - 1) {
                    return android.util.Pair.create(400, "Arquivo inválido".getBytes(StandardCharsets.UTF_8));
                }
                String documentUrl = new String(copiedBody, 0, separator, StandardCharsets.UTF_8);
                String requestedName = new String(
                    copiedBody, separator + 1, copiedBody.length - separator - 1, StandardCharsets.UTF_8);
                URL checkedUrl = new URL(documentUrl);
                if (!isOfficialSuapDocumentUrl(checkedUrl)) {
                    return android.util.Pair.create(400, "Endereço SUAP inválido".getBytes(StandardCharsets.UTF_8));
                }

                HttpResponse response = new MakepadNetwork()
                    .performHttpRequest(documentUrl, "GET", "X-SUAP-Request: 1\r\n", null).get();
                if (response.getStatusCode() < 200 || response.getStatusCode() >= 300) {
                    return android.util.Pair.create(502, "Não foi possível baixar o arquivo do SUAP".getBytes(StandardCharsets.UTF_8));
                }
                String headers = response.getHeaders();
                String finalPath = headerValue(headers, "X-SUAP-Final-Path");
                String contentType = headerValue(headers, "Content-Type");
                if (finalPath.startsWith("/accounts/login") || contentType.toLowerCase().startsWith("text/html")) {
                    return android.util.Pair.create(401, "A sessão SUAP expirou ou o arquivo não está disponível".getBytes(StandardCharsets.UTF_8));
                }
                fileBytes = response.getBody();
                if (fileBytes == null || fileBytes.length == 0 || fileBytes.length > 52428800) {
                    return android.util.Pair.create(413, "Arquivo vazio ou maior que 50 MB".getBytes(StandardCharsets.UTF_8));
                }
                boolean isPdf = hasPdfHeader(fileBytes);
                String fileName = safeSuapFileName(requestedName);
                if (fileName.toLowerCase().endsWith(".pdf") && !isPdf) {
                    return android.util.Pair.create(415, "O SUAP retornou um conteúdo que não é PDF".getBytes(StandardCharsets.UTF_8));
                }
                if (isPdf && !fileName.toLowerCase().endsWith(".pdf")) {
                    fileName += ".pdf";
                }
                String mimeType = isPdf ? "application/pdf" : contentType.split(";", 2)[0].trim();
                if (!isPdf && (mimeType.isEmpty() || mimeType.toLowerCase().startsWith("text/")
                    || "application/pdf".equalsIgnoreCase(mimeType))) {
                    mimeType = "application/octet-stream";
                }

                ContentValues values = new ContentValues();
                values.put(MediaStore.MediaColumns.DISPLAY_NAME, fileName);
                values.put(MediaStore.MediaColumns.MIME_TYPE, mimeType);
                values.put(MediaStore.MediaColumns.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS + "/SUAP");
                values.put(MediaStore.MediaColumns.IS_PENDING, 1);
                savedUri = getContentResolver().insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values);
                if (savedUri == null) {
                    throw new IOException("Downloads storage unavailable");
                }
                try (OutputStream output = getContentResolver().openOutputStream(savedUri)) {
                    if (output == null) {
                        throw new IOException("Downloads stream unavailable");
                    }
                    output.write(fileBytes);
                    output.flush();
                }
                ContentValues completed = new ContentValues();
                completed.put(MediaStore.MediaColumns.IS_PENDING, 0);
                getContentResolver().update(savedUri, completed, null, null);
                Uri openedUri = savedUri;
                String openedMimeType = mimeType;
                runOnUiThread(() -> openDownloadedFile(openedUri, openedMimeType));
                return android.util.Pair.create(
                    200, "Arquivo salvo em Downloads/SUAP".getBytes(StandardCharsets.UTF_8));
            } catch (Exception ignored) {
                if (savedUri != null) {
                    getContentResolver().delete(savedUri, null, null);
                }
                return android.util.Pair.create(500, "Falha ao salvar o arquivo".getBytes(StandardCharsets.UTF_8));
            } finally {
                Arrays.fill(copiedBody, (byte) 0);
                if (fileBytes != null) {
                    Arrays.fill(fileBytes, (byte) 0);
                }
            }
        }).thenAccept(result -> runOnUiThread(() -> {
            MakepadNative.onHttpResponse(id, metadataId, result.first, "", result.second);
            Arrays.fill(result.second, (byte) 0);
        }));
    }

    private boolean isOfficialSuapDocumentUrl(URL url) {
        return "https".equalsIgnoreCase(url.getProtocol())
            && "suap.ifal.edu.br".equalsIgnoreCase(url.getHost())
            && (url.getPort() == -1 || url.getPort() == 443)
            && url.getUserInfo() == null
            && url.getPath() != null
            && !url.getPath().startsWith("/accounts/login");
    }

    private String headerValue(String headers, String requestedName) {
        if (headers == null) {
            return "";
        }
        for (String line : headers.split("\\r?\\n")) {
            int separator = line.indexOf(':');
            if (separator > 0 && requestedName.equalsIgnoreCase(line.substring(0, separator).trim())) {
                return line.substring(separator + 1).trim();
            }
        }
        return "";
    }

    private boolean hasPdfHeader(byte[] bytes) {
        int limit = Math.min(bytes.length - 4, 1024);
        for (int index = 0; index < limit; index++) {
            if (bytes[index] == '%' && bytes[index + 1] == 'P' && bytes[index + 2] == 'D'
                && bytes[index + 3] == 'F' && bytes[index + 4] == '-') {
                return true;
            }
        }
        return false;
    }

    private String safeSuapFileName(String name) {
        String safe = name == null ? "" : name.trim();
        int slash = Math.max(safe.lastIndexOf('/'), safe.lastIndexOf('\\'));
        if (slash >= 0) {
            safe = safe.substring(slash + 1);
        }
        safe = safe.replaceAll("[^\\p{L}\\p{N}._ -]", "_").trim();
        if (safe.isEmpty() || safe.equals(".") || safe.equals("..")) {
            safe = "arquivo-suap";
        }
        return safe.length() > 120 ? safe.substring(0, 120) : safe;
    }

    private void openDownloadedFile(Uri uri, String mimeType) {
        Intent viewer = new Intent(Intent.ACTION_VIEW);
        viewer.setDataAndType(uri, mimeType);
        viewer.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        try {
            startActivity(Intent.createChooser(viewer, "Abrir arquivo"));
        } catch (Exception ignored) {
            // The file remains available in Downloads/SUAP if no PDF viewer is installed.
        }
    }

    private void handleSuapBulletinExportRequest(long id, long metadataId, byte[] requestBody) {
        byte[] copiedBody = requestBody == null ? new byte[0] : requestBody.clone();
        if (requestBody != null) {
            Arrays.fill(requestBody, (byte) 0);
        }
        CompletableFuture.supplyAsync(() -> {
            android.graphics.pdf.PdfDocument document = new android.graphics.pdf.PdfDocument();
            byte[] pdfBytes = null;
            Uri savedUri = null;
            try {
                if (copiedBody.length == 0 || copiedBody.length > 60000) {
                    return android.util.Pair.create(400, "Boletim vazio ou grande demais".getBytes(StandardCharsets.UTF_8));
                }
                String report = new String(copiedBody, StandardCharsets.UTF_8);
                android.graphics.Paint titlePaint = new android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG);
                titlePaint.setColor(Color.rgb(0, 91, 150));
                titlePaint.setTextSize(18);
                titlePaint.setTypeface(android.graphics.Typeface.create("sans-serif", android.graphics.Typeface.BOLD));
                android.graphics.Paint bodyPaint = new android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG);
                bodyPaint.setColor(Color.rgb(20, 47, 79));
                bodyPaint.setTextSize(10);
                int pageNumber = 1;
                PdfDocument.Page page = document.startPage(
                    new PdfDocument.PageInfo.Builder(595, 842, pageNumber).create());
                android.graphics.Canvas canvas = page.getCanvas();
                canvas.drawText("Boletim acadêmico · SUAP IFAL", 40, 42, titlePaint);
                float y = 72;
                for (String line : report.split("\\r?\\n", -1)) {
                    if (line.isEmpty()) {
                        y += 8;
                        continue;
                    }
                    int offset = 0;
                    while (offset < line.length()) {
                        int count = bodyPaint.breakText(line, offset, line.length(), true, 515, null);
                        if (count <= 0) {
                            count = 1;
                        }
                        if (y > 790) {
                            document.finishPage(page);
                            pageNumber += 1;
                            page = document.startPage(
                                new PdfDocument.PageInfo.Builder(595, 842, pageNumber).create());
                            canvas = page.getCanvas();
                            y = 48;
                        }
                        canvas.drawText(line.substring(offset, offset + count), 40, y, bodyPaint);
                        y += 16;
                        offset += count;
                    }
                }
                document.finishPage(page);
                java.io.ByteArrayOutputStream output = new java.io.ByteArrayOutputStream();
                document.writeTo(output);
                pdfBytes = output.toByteArray();
                Arrays.fill(output.toByteArray(), (byte) 0);
                if (pdfBytes.length == 0 || pdfBytes.length > 10485760) {
                    return android.util.Pair.create(413, "PDF inválido ou grande demais".getBytes(StandardCharsets.UTF_8));
                }
                ContentValues values = new ContentValues();
                values.put(MediaStore.MediaColumns.DISPLAY_NAME,
                    "Boletim-SUAP-" + System.currentTimeMillis() + ".pdf");
                values.put(MediaStore.MediaColumns.MIME_TYPE, "application/pdf");
                values.put(MediaStore.MediaColumns.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS + "/SUAP");
                values.put(MediaStore.MediaColumns.IS_PENDING, 1);
                savedUri = getContentResolver().insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values);
                if (savedUri == null) {
                    throw new IOException("Downloads storage unavailable");
                }
                try (OutputStream file = getContentResolver().openOutputStream(savedUri)) {
                    if (file == null) {
                        throw new IOException("Downloads stream unavailable");
                    }
                    file.write(pdfBytes);
                    file.flush();
                }
                ContentValues completed = new ContentValues();
                completed.put(MediaStore.MediaColumns.IS_PENDING, 0);
                getContentResolver().update(savedUri, completed, null, null);
                Uri exportedPdf = savedUri;
                runOnUiThread(() -> openDownloadedFile(exportedPdf, "application/pdf"));
                return android.util.Pair.create(
                    200, "PDF salvo em Downloads/SUAP".getBytes(StandardCharsets.UTF_8));
            } catch (Exception ignored) {
                if (savedUri != null) {
                    getContentResolver().delete(savedUri, null, null);
                }
                return android.util.Pair.create(500, "Falha ao exportar o boletim".getBytes(StandardCharsets.UTF_8));
            } finally {
                document.close();
                Arrays.fill(copiedBody, (byte) 0);
                if (pdfBytes != null) {
                    Arrays.fill(pdfBytes, (byte) 0);
                }
            }
        }).thenAccept(result -> runOnUiThread(() -> {
            MakepadNative.onHttpResponse(id, metadataId, result.first, "", result.second);
            Arrays.fill(result.second, (byte) 0);
        }));
    }

    private static final String suapCredentialsKeyAlias = "suap_mobile_credentials_v1";
    private static final String sigaaCredentialsKeyAlias = "sigaa_mobile_credentials_v1";
    private static final String suapCredentialsMagic = "SUAP";
    private static final String sigaaCredentialsMagic = "SIGA";
    private void handleSuapCredentialsRequest(long id, long metadataId, String url, byte[] requestBody) {
        handleCredentialsRequest(id, metadataId, url, requestBody, "SUAP");
    }
    private void handleSigaaCredentialsRequest(long id, long metadataId, String url, byte[] requestBody) {
        handleCredentialsRequest(id, metadataId, url, requestBody, "SIGAA");
    }
    private void handleCredentialsRequest(long id, long metadataId, String url, byte[] requestBody, String service) {
        String diagnosticAction = null;
        if ("SUAP".equals(service)) {
            if (credentialsUrl(service, "save").equals(url)) {
                diagnosticAction = "save";
            } else if (credentialsUrl(service, "status").equals(url)) {
                diagnosticAction = "status";
            } else if (credentialsUrl(service, "load").equals(url)) {
                diagnosticAction = "load";
            }
        }
        final String safeCredentialAction = diagnosticAction;
        if (safeCredentialAction != null) {
            appendDiagnostic("SUAP_AUTH: stage=credential_store_start action=" + safeCredentialAction);
        }
        byte[] copiedBody = requestBody == null ? new byte[0] : requestBody.clone();
        if (requestBody != null) {
            Arrays.fill(requestBody, (byte) 0);
        }
        CompletableFuture.supplyAsync(() -> {
            try {
                if (credentialsUrl(service, "save").equals(url)) {
                    saveCredentials(copiedBody, service);
                    return android.util.Pair.create(200, "saved".getBytes(StandardCharsets.UTF_8));
                }
                byte[] plaintext = readCredentials(service);
                if (plaintext == null) {
                    if (safeCredentialAction != null) {
                        appendDiagnostic("SUAP_AUTH: stage=credential_store_missing action="
                            + safeCredentialAction);
                    }
                    return android.util.Pair.create(
                        credentialsUrl(service, "status").equals(url) ? 404 : 410, new byte[0]);
                }
                int separator = -1;
                for (int index = 0; index < plaintext.length; index++) {
                    if (plaintext[index] == 0) {
                        separator = index;
                        break;
                    }
                }
                if (separator <= 0 || separator == plaintext.length - 1) {
                    Arrays.fill(plaintext, (byte) 0);
                    if (safeCredentialAction != null) {
                        appendDiagnostic("SUAP_AUTH: stage=credential_store_corrupt action="
                            + safeCredentialAction + " reason=separator_invalid");
                    }
                    return android.util.Pair.create(500, new byte[0]);
                }
                byte[] responseBody;
                if (credentialsUrl(service, "status").equals(url)) {
                    responseBody = Arrays.copyOfRange(plaintext, 0, separator);
                    Arrays.fill(plaintext, (byte) 0);
                } else if (credentialsUrl(service, "load").equals(url)) {
                    responseBody = plaintext;
                } else {
                    Arrays.fill(plaintext, (byte) 0);
                    return android.util.Pair.create(404, new byte[0]);
                }
                return android.util.Pair.create(200, responseBody);
            } catch (Exception error) {
                if (safeCredentialAction != null) {
                    appendDiagnostic("SUAP_AUTH: stage=credential_store_failed action="
                        + safeCredentialAction + " error_type=" + error.getClass().getSimpleName());
                }
                return android.util.Pair.create(500, new byte[0]);
            } finally {
                Arrays.fill(copiedBody, (byte) 0);
            }
        }).thenAccept(response -> runOnUiThread(() -> {
            if (safeCredentialAction != null) {
                appendDiagnostic("SUAP_AUTH: stage=credential_store_complete action="
                    + safeCredentialAction + " status=" + response.first);
            }
            MakepadNative.onHttpResponse(id, metadataId, response.first, "", response.second);
            Arrays.fill(response.second, (byte) 0);
        }));
    }

    private String credentialsUrl(String service, String action) {
        String scheme = "SIGAA".equals(service) ? "sigaa-native" : "suap-native";
        return scheme + "://credentials/" + action;
    }

    private String credentialsKeyAlias(String service) {
        return "SIGAA".equals(service) ? sigaaCredentialsKeyAlias : suapCredentialsKeyAlias;
    }

    private String credentialsMagic(String service) {
        return "SIGAA".equals(service) ? sigaaCredentialsMagic : suapCredentialsMagic;
    }

    private String credentialsFileName(String service) {
        return "SIGAA".equals(service) ? "sigaa-credentials.bin" : "credentials.bin";
    }

    private void saveSuapCredentials(byte[] plaintext) throws Exception {
        saveCredentials(plaintext, "SUAP");
    }

    private void saveSigaaCredentials(byte[] plaintext) throws Exception {
        saveCredentials(plaintext, "SIGAA");
    }

    private void saveCredentials(byte[] plaintext, String service) throws Exception {
        if (plaintext.length > 4096) {
            throw new IllegalArgumentException("credential record is too large");
        }
        int separator = -1;
        for (int index = 0; index < plaintext.length; index++) {
            if (plaintext[index] == 0) {
                separator = index;
                break;
            }
        }
        if (separator <= 0 || separator == plaintext.length - 1) {
            throw new IllegalArgumentException("invalid credential record");
        }
        String username = new String(plaintext, 0, separator, StandardCharsets.UTF_8);
        if (username.trim().isEmpty() || username.length() > 128) {
            throw new IllegalArgumentException("invalid credential record");
        }
        for (int index = 0; index < username.length(); index++) {
            char character = username.charAt(index);
            if (Character.isISOControl(character)
                || ("SUAP".equals(service) && !Character.isDigit(character))) {
                throw new IllegalArgumentException("invalid credential record");
            }
        }
        for (int index = separator + 1; index < plaintext.length; index++) {
            if (plaintext[index] == 0) {
                throw new IllegalArgumentException("invalid credential record");
            }
        }

        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.ENCRYPT_MODE, getCredentialsKey(service));
        byte[] iv = cipher.getIV();
        byte[] ciphertext = cipher.doFinal(plaintext);
        ByteBuffer record = ByteBuffer.allocate(8 + iv.length + ciphertext.length);
        record.put(credentialsMagic(service).getBytes(StandardCharsets.US_ASCII));
        record.putInt(iv.length);
        record.put(iv);
        record.put(ciphertext);

        File directory = new File(getFilesDir(), "suap_secure");
        String fileName = credentialsFileName(service);
        File temporary = new File(directory, fileName + ".tmp");
        File destination = new File(directory, fileName);
        try {
            if (!directory.exists() && !directory.mkdirs()) {
                throw new IOException("secure credential directory unavailable");
            }
            try (FileOutputStream output = new FileOutputStream(temporary, false)) {
                output.write(record.array());
                output.getFD().sync();
            }
            Os.rename(temporary.getAbsolutePath(), destination.getAbsolutePath());
        } finally {
            Arrays.fill(ciphertext, (byte) 0);
            Arrays.fill(iv, (byte) 0);
            Arrays.fill(record.array(), (byte) 0);
            if (temporary.exists()) {
                temporary.delete();
            }
        }
    }

    private byte[] readSuapCredentials() throws Exception {
        return readCredentials("SUAP");
    }

    private byte[] readSigaaCredentials() throws Exception {
        return readCredentials("SIGAA");
    }

    private byte[] readCredentials(String service) throws Exception {
        File file = new File(
            new File(getFilesDir(), "suap_secure"), credentialsFileName(service));
        if (!file.isFile()) {
            return null;
        }
        if (file.length() < 8 || file.length() > 8192) {
            throw new IOException("invalid secure credential record size");
        }
        byte[] record = new byte[(int) file.length()];
        try (FileInputStream input = new FileInputStream(file)) {
            int offset = 0;
            while (offset < record.length) {
                int count = input.read(record, offset, record.length - offset);
                if (count < 0) {
                    throw new IOException("truncated secure credential record");
                }
                offset += count;
            }
        }
        if (record.length < 8 || !credentialsMagic(service).equals(
            new String(record, 0, 4, StandardCharsets.US_ASCII))) {
            Arrays.fill(record, (byte) 0);
            throw new IOException("invalid secure credential record");
        }
        ByteBuffer buffer = ByteBuffer.wrap(record);
        buffer.position(4);
        int ivLength = buffer.getInt();
        if (ivLength != 12 || buffer.remaining() <= ivLength + 16) {
            Arrays.fill(record, (byte) 0);
            throw new IOException("invalid secure credential record");
        }
        byte[] iv = new byte[ivLength];
        buffer.get(iv);
        byte[] ciphertext = new byte[buffer.remaining()];
        buffer.get(ciphertext);
        try {
            Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
            cipher.init(Cipher.DECRYPT_MODE, getCredentialsKey(service), new GCMParameterSpec(128, iv));
            return cipher.doFinal(ciphertext);
        } finally {
            Arrays.fill(record, (byte) 0);
            Arrays.fill(ciphertext, (byte) 0);
            Arrays.fill(iv, (byte) 0);
        }
    }

    private SecretKey getSuapCredentialsKey() throws Exception {
        return getCredentialsKey("SUAP");
    }

    private SecretKey getSigaaCredentialsKey() throws Exception {
        return getCredentialsKey("SIGAA");
    }

    private SecretKey getCredentialsKey(String service) throws Exception {
        String alias = credentialsKeyAlias(service);
        KeyStore keyStore = KeyStore.getInstance("AndroidKeyStore");
        keyStore.load(null);
        if (keyStore.containsAlias(alias)) {
            return (SecretKey) keyStore.getKey(alias, null);
        }
        KeyGenerator generator = KeyGenerator.getInstance(
            KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore");
        generator.init(new KeyGenParameterSpec.Builder(
            alias,
            KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setRandomizedEncryptionRequired(true)
            .setUserAuthenticationRequired(false)
            .build());
        return generator.generateKey();
    }

    private void openSuapLoginWebView(long id, long metadataId, byte[] requestBody) {
        byte[] copiedBody = requestBody == null ? new byte[0] : requestBody.clone();
        if (requestBody != null) {
            Arrays.fill(requestBody, (byte) 0);
        }
        String username = null;
        String password = null;
        if (copiedBody.length > 0) {
            int separator = -1;
            for (int index = 0; index < copiedBody.length; index++) {
                if (copiedBody[index] == 0) {
                    separator = index;
                    break;
                }
            }
            if (separator <= 0 || separator == copiedBody.length - 1) {
                Arrays.fill(copiedBody, (byte) 0);
                appendDiagnostic("SUAP_AUTH: stage=credentials_payload_invalid");
                runOnUiThread(() -> MakepadNative.onHttpResponse(id, metadataId, 400, "", new byte[0]));
                return;
            }
            username = new String(copiedBody, 0, separator, StandardCharsets.UTF_8);
            password = new String(
                copiedBody, separator + 1, copiedBody.length - separator - 1, StandardCharsets.UTF_8);
            Arrays.fill(copiedBody, (byte) 0);
            if (!username.matches("[0-9]{1,20}")) {
                appendDiagnostic("SUAP_AUTH: stage=credentials_payload_invalid");
                runOnUiThread(() -> MakepadNative.onHttpResponse(id, metadataId, 400, "", new byte[0]));
                return;
            }
        }
        final String loginUsername = username;
        final String loginPassword = password;
        runOnUiThread(() -> {
            if (activityRoot == null) {
                appendDiagnostic("SUAP_AUTH: stage=webview_unavailable");
                MakepadNative.onHttpRequestError(id, metadataId, "SUAP login view is unavailable.");
                return;
            }
            if (suapLoginWebView != null) {
                appendDiagnostic("SUAP_AUTH: stage=webview_already_open");
                MakepadNative.onHttpRequestError(id, metadataId, "SUAP authentication is already open.");
                return;
            }
            suapLoginRequestId = id;
            suapLoginMetadataId = metadataId;
            suapLoginAuthenticated = false;
            suapLoginCredentialsProvided = loginUsername != null && loginPassword != null;
            suapLoginSubmitStarted = false;
            suapLoginRejected = false;
            suapLoginBulletinRequested = false;
            suapLoginCaptchaReported = false;
            suapLoginUsername = loginUsername;
            suapLoginLastProbeResult = null;
            appendDiagnostic("SUAP_AUTH: stage=webview_open mode="
                + (suapLoginCredentialsProvided ? "saved_credentials" : "manual"));

            LinearLayout overlay = new LinearLayout(this);
            overlay.setOrientation(LinearLayout.VERTICAL);
            overlay.setBackgroundColor(Color.WHITE);
            overlay.setElevation(suapDp(8));

            LinearLayout toolbar = new LinearLayout(this);
            toolbar.setOrientation(LinearLayout.HORIZONTAL);
            toolbar.setGravity(Gravity.CENTER_VERTICAL);
            toolbar.setPadding(suapDp(16), 0, suapDp(12), 0);
            toolbar.setBackgroundColor(Color.rgb(0, 91, 150));

            TextView title = new TextView(this);
            title.setText("Entrar no SUAP oficial");
            title.setTextColor(Color.WHITE);
            title.setTextSize(16);
            title.setGravity(Gravity.CENTER_VERTICAL);
            toolbar.addView(title, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1));

            Button close = new Button(this);
            close.setText("Fechar");
            close.setTextColor(Color.WHITE);
            close.setBackgroundColor(Color.rgb(8, 127, 114));
            close.setOnClickListener(ignored -> completeSuapLogin(suapLoginAuthenticated));
            toolbar.addView(close, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.MATCH_PARENT));

            WebView webView = new WebView(this);
            suapLoginWebView = webView;
            webView.setBackgroundColor(Color.WHITE);
            WebSettings settings = webView.getSettings();
            settings.setJavaScriptEnabled(true);
            settings.setDomStorageEnabled(true);
            settings.setAllowFileAccess(false);
            settings.setAllowContentAccess(false);
            settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
            CookieManager cookieManager = CookieManager.getInstance();
            cookieManager.setAcceptCookie(true);
            cookieManager.setAcceptThirdPartyCookies(webView, true);

            webView.setWebViewClient(new WebViewClient() {
                @Override
                public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                    String target = request.getUrl().toString();
                    if (!isAllowedSuapWebViewUrl(target)) {
                        appendDiagnostic("SUAP_AUTH: stage=navigation_blocked route=" + safeSuapRoute(target));
                        return true;
                    }
                    return false;
                }

                @Override
                public boolean shouldOverrideUrlLoading(WebView view, String url) {
                    if (!isAllowedSuapWebViewUrl(url)) {
                        appendDiagnostic("SUAP_AUTH: stage=navigation_blocked route=" + safeSuapRoute(url));
                        return true;
                    }
                    return false;
                }

                @Override
                public void onPageStarted(WebView view, String url, android.graphics.Bitmap favicon) {
                    super.onPageStarted(view, url, favicon);
                    if (view == suapLoginWebView) {
                        appendDiagnostic("SUAP_AUTH: stage=page_started route=" + safeSuapRoute(url));
                    }
                }

                @Override
                public void onPageCommitVisible(WebView view, String url) {
                    super.onPageCommitVisible(view, url);
                    if (view == suapLoginWebView) {
                        appendDiagnostic("SUAP_AUTH: stage=page_commit_visible route=" + safeSuapRoute(url));
                    }
                }

                @Override
                public void onReceivedError(
                    WebView view, WebResourceRequest request, android.webkit.WebResourceError error) {
                    super.onReceivedError(view, request, error);
                    if (view == suapLoginWebView && request.isForMainFrame()) {
                        revealSuapLoginWebView();
                        appendDiagnostic("SUAP_AUTH: stage=webview_network_error route="
                            + safeSuapRoute(request.getUrl().toString())
                            + " code=" + (error == null ? -1 : error.getErrorCode()));
                    }
                }

                @Override
                public void onReceivedHttpError(
                    WebView view, WebResourceRequest request, android.webkit.WebResourceResponse response) {
                    super.onReceivedHttpError(view, request, response);
                    if (view == suapLoginWebView && request.isForMainFrame()) {
                        revealSuapLoginWebView();
                        appendDiagnostic("SUAP_AUTH: stage=webview_http_error route="
                            + safeSuapRoute(request.getUrl().toString())
                            + " status=" + (response == null ? -1 : response.getStatusCode()));
                    }
                }

                @Override
                public void onReceivedSslError(
                    WebView view, android.webkit.SslErrorHandler handler, android.net.http.SslError error) {
                    if (view == suapLoginWebView) {
                        revealSuapLoginWebView();
                        appendDiagnostic("SUAP_AUTH: stage=ssl_error route=" + safeSuapRoute(view.getUrl())
                            + " primary_error=" + (error == null ? -1 : error.getPrimaryError()));
                    }
                    handler.cancel();
                }

                @Override
                public void onPageFinished(WebView view, String url) {
                    super.onPageFinished(view, url);
                    if (view != suapLoginWebView) {
                        return;
                    }
                    appendDiagnostic("SUAP_AUTH: stage=page_finished route=" + safeSuapRoute(url));
                    if (!isOfficialSuapPage(url)) {
                        if (suapLoginCredentialsProvided && isAllowedSuapWebViewUrl(url)) {
                            revealSuapLoginWebView();
                            appendDiagnostic("SUAP_AUTH: stage=challenge_page_shown route=challenge");
                        }
                        return;
                    }
                    Uri pageUri = Uri.parse(url);
                    String pagePath = pageUri.getPath() == null ? "/" : pageUri.getPath();
                    boolean isLoginPage = pagePath.startsWith("/accounts/login");
                    if (isLoginPage) {
                        if (suapLoginCredentialsProvided && !suapLoginSubmitStarted) {
                            attemptSuapCredentialForm(view, title, close, loginUsername, loginPassword, 0);
                        } else if (suapLoginSubmitStarted) {
                            inspectSuapLoginFailure(view, title);
                        }
                        return;
                    }
                    appendDiagnostic("SUAP_AUTH: stage=session_check_started route=" + safeSuapRoute(url));
                    String checkAuthenticated =
                        "(function(){var path=document.location.pathname;"
                        + "var logout=!!document.querySelector('a[href*=\"/accounts/logout\"],form[action*=\"/accounts/logout\"]');"
                        + "var student=/^\\/edu\\/aluno\\/\\d+\\/?$/.test(path);"
                        + "var landing=path==='/'||path.indexOf('/dashboard')>=0"
                        + "||(path.charAt(0)==='/'&&path.indexOf('/accounts/login')!==0&&path.indexOf('/edu/aluno/')!==0);"
                        + "return !!document.body&&!document.querySelector('input[type=password],input[name=password]')"
                        + "&&(logout||student||landing);})()";
                    view.evaluateJavascript(checkAuthenticated, result -> {
                        if (suapLoginWebView != view) {
                            return;
                        }
                        if (!"true".equals(result)) {
                            appendDiagnostic("SUAP_AUTH: stage=session_check_result result=not_confirmed route="
                                + safeSuapRoute(url));
                            appendDiagnostic("SUAP_AUTH: stage=session_not_confirmed route=" + safeSuapRoute(url));
                            revealSuapLoginWebView();
                            return;
                        }
                        appendDiagnostic("SUAP_AUTH: stage=session_check_result result=confirmed route="
                            + safeSuapRoute(url));
                        suapLoginAuthenticated = true;
                        boolean cookiesPresent = CookieManager.getInstance().getCookie("https://suap.ifal.edu.br") != null;
                        appendDiagnostic("SUAP_AUTH: stage=authenticated route=" + safeSuapRoute(url)
                            + " cookie_present=" + cookiesPresent);
                        if (suapLoginCredentialsProvided) {
                            String expectedPath = "/edu/aluno/" + suapLoginUsername + "/";
                            boolean onBulletin = expectedPath.equals(pagePath)
                                && "boletim".equals(pageUri.getQueryParameter("tab"));
                            if (!onBulletin && !suapLoginBulletinRequested) {
                                suapLoginBulletinRequested = true;
                                String bulletinUrl = "https://suap.ifal.edu.br" + expectedPath + "?tab=boletim";
                                appendDiagnostic("SUAP_AUTH: stage=bulletin_navigation route=/edu/aluno/{matricula}");
                                view.loadUrl(bulletinUrl);
                            } else if (onBulletin) {
                                appendDiagnostic("SUAP_AUTH: stage=bulletin_loaded cookie_present=" + cookiesPresent);
                                title.setText("Sessão SUAP confirmada");
                                close.setText("Concluir");
                                completeSuapLogin(true);
                            }
                        } else {
                            title.setText("Sessão SUAP reconhecida");
                            close.setText("Concluir");
                        }
                    });
                }
            });

            webView.setWebChromeClient(new WebChromeClient() {
                @Override
                public boolean onConsoleMessage(ConsoleMessage message) {
                    if (message != null && message.messageLevel() == ConsoleMessage.MessageLevel.ERROR
                        && webView == suapLoginWebView) {
                        appendDiagnostic("SUAP_AUTH: stage=webview_console_error route="
                            + safeSuapRoute(message.sourceId()) + " line=" + message.lineNumber());
                    }
                    return true;
                }
            });

            overlay.addView(toolbar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, suapDp(56)));
            overlay.addView(webView, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1));
            suapLoginOverlay = overlay;
            if (suapLoginCredentialsProvided) {
                // Match the legacy flow: keep automatic login out of the way;
                // reveal the real portal only when CAPTCHA or an error needs action.
                overlay.setVisibility(View.INVISIBLE);
            }
            activityRoot.addView(overlay, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
            appendDiagnostic("SUAP_AUTH: stage=webview_load_requested route=/accounts/login");
            webView.loadUrl("https://suap.ifal.edu.br/accounts/login/");
            new android.os.Handler(android.os.Looper.getMainLooper()).postDelayed(() -> {
                if (webView == suapLoginWebView && suapLoginCredentialsProvided
                    && !suapLoginAuthenticated) {
                    appendDiagnostic("SUAP_AUTH: stage=login_timeout last_route="
                        + safeSuapRoute(webView.getUrl()) + " form_submitted=" + suapLoginSubmitStarted
                        + " captcha_seen=" + suapLoginCaptchaReported);
                    revealSuapLoginWebView();
                    if (suapLoginSubmitStarted && !suapLoginCaptchaReported) {
                        title.setText("O SUAP ainda não confirmou o login");
                    }
                }
            }, 30000);
        });
    }

    private void revealSuapLoginWebView() {
        if (suapLoginOverlay != null) {
            suapLoginOverlay.setVisibility(View.VISIBLE);
        }
    }

    private void attemptSuapCredentialForm(
        WebView view, TextView title, Button close, String username, String password, int attempt) {
        if (view != suapLoginWebView || suapLoginSubmitStarted || suapLoginAuthenticated) {
            return;
        }
        String jsUsername = org.json.JSONObject.quote(username);
        String jsPassword = org.json.JSONObject.quote(password);
        String inspectAndFill =
            "(function(){"
            + "var err=document.querySelector('.errornote,.alert-danger,.alert-error,.errorlist');"
            + "var message=err&&err.innerText?err.innerText:'';"
            + "if(/inválid|incorret|usuário|senha|credencial|invalid|incorrect/i.test(message))return 'rejected';"
            + "var captcha=document.querySelector('.g-recaptcha,#g-recaptcha-response,iframe[src*=recaptcha],iframe[src*=hcaptcha]');"
            + "if(captcha&&captcha.offsetParent!==null)return 'captcha';"
            + "var u=document.querySelector('input[name=username],#id_username');"
            + "var p=document.querySelector('input[name=password],#id_password');"
            + "if(!u||!p)return 'missing';var f=u.form||p.form;if(!f)return 'form_missing';"
            + "u.value=" + jsUsername + ";p.value=" + jsPassword + ";"
            + "u.dispatchEvent(new Event('input',{bubbles:true}));"
            + "p.dispatchEvent(new Event('input',{bubbles:true}));"
            + "u.dispatchEvent(new Event('change',{bubbles:true}));"
            + "p.dispatchEvent(new Event('change',{bubbles:true}));return 'ready';})()";
        view.evaluateJavascript(inspectAndFill, result -> {
            if (view != suapLoginWebView || suapLoginSubmitStarted) {
                return;
            }
            String probeResult = "unknown";
            if ("\"ready\"".equals(result)) {
                probeResult = "ready";
            } else if ("\"rejected\"".equals(result)) {
                probeResult = "rejected";
            } else if ("\"captcha\"".equals(result)) {
                probeResult = "captcha";
            } else if ("\"missing\"".equals(result)) {
                probeResult = "fields_missing";
            } else if ("\"form_missing\"".equals(result)) {
                probeResult = "form_missing";
            }
            if (!probeResult.equals(suapLoginLastProbeResult)) {
                suapLoginLastProbeResult = probeResult;
                appendDiagnostic("SUAP_AUTH: stage=form_probe attempt=" + (attempt + 1)
                    + " result=" + probeResult);
            }
            if ("\"rejected\"".equals(result)) {
                revealSuapLoginWebView();
                suapLoginRejected = true;
                title.setText("Credenciais recusadas pelo SUAP");
                appendDiagnostic("SUAP_AUTH: stage=credentials_rejected route=/accounts/login");
                return;
            }
            if ("\"captcha\"".equals(result)) {
                revealSuapLoginWebView();
                title.setText("Conclua a verificação do SUAP");
                if (!suapLoginCaptchaReported) {
                    suapLoginCaptchaReported = true;
                    appendDiagnostic("SUAP_AUTH: stage=captcha_detected route=/accounts/login");
                }
                return;
            }
            if ("\"ready\"".equals(result)) {
                appendDiagnostic("SUAP_AUTH: stage=login_form_found route=/accounts/login");
                appendDiagnostic("SUAP_AUTH: stage=credentials_filled route=/accounts/login");
                suapLoginSubmitStarted = true;
                String submit =
                    "(function(){var u=document.querySelector('input[name=username],#id_username');"
                    + "var p=document.querySelector('input[name=password],#id_password');"
                    + "var f=u&&(u.form||(p&&p.form));if(!f)return 'form_missing';"
                    + "var b=f.querySelector('input[type=submit],button[type=submit],button.primary,button.btn-primary');"
                    + "if(b){b.click();return 'button_click';}"
                    + "if(f.requestSubmit){f.requestSubmit();return 'request_submit';}"
                    + "f.submit();return 'native_submit';})()";
                view.evaluateJavascript(submit, submitResult -> {
                    if (view != suapLoginWebView) {
                        return;
                    }
                    if ("\"button_click\"".equals(submitResult)
                        || "\"request_submit\"".equals(submitResult)
                        || "\"native_submit\"".equals(submitResult)) {
                        String submitMethod = "\"button_click\"".equals(submitResult) ? "button_click"
                            : "\"request_submit\"".equals(submitResult) ? "request_submit" : "native_submit";
                        appendDiagnostic("SUAP_AUTH: stage=form_submitted route=/accounts/login method="
                            + submitMethod);
                    } else {
                        revealSuapLoginWebView();
                        appendDiagnostic("SUAP_AUTH: stage=form_submit_failed route=/accounts/login reason="
                            + ("\"form_missing\"".equals(submitResult) ? "form_missing" : "script_result_unknown"));
                        title.setText("Formulário do SUAP indisponível");
                    }
                });
                return;
            }
            if (attempt >= 20) {
                revealSuapLoginWebView();
                appendDiagnostic("SUAP_AUTH: stage=login_form_not_found route=/accounts/login attempts="
                    + (attempt + 1) + " reason=" + probeResult);
                title.setText("Não foi possível localizar o formulário do SUAP");
                close.setText("Fechar");
                return;
            }
            new android.os.Handler(android.os.Looper.getMainLooper()).postDelayed(
                () -> attemptSuapCredentialForm(view, title, close, username, password, attempt + 1), 100);
        });
    }

    private void inspectSuapLoginFailure(WebView view, TextView title) {
        String js =
            "(function(){var e=document.querySelector('.errornote,.alert-danger,.alert-error,.errorlist');"
            + "var m=e&&e.innerText?e.innerText:'';"
            + "return /inválid|incorret|usuário|senha|credencial|invalid|incorrect/i.test(m)?'rejected':'unconfirmed';})()";
        view.evaluateJavascript(js, result -> {
            if (view != suapLoginWebView) {
                return;
            }
            if ("\"rejected\"".equals(result)) {
                revealSuapLoginWebView();
                suapLoginRejected = true;
                title.setText("Credenciais recusadas pelo SUAP");
                appendDiagnostic("SUAP_AUTH: stage=credentials_rejected route=/accounts/login");
            } else {
                revealSuapLoginWebView();
                appendDiagnostic("SUAP_AUTH: stage=login_not_confirmed route=/accounts/login");
                title.setText("O SUAP ainda não confirmou o login");
            }
        });
    }

    private boolean isAllowedSuapDiagnosticStage(String stage) {
        switch (stage) {
            case "credential_status_requested":
            case "credential_status_available":
            case "credential_status_missing":
            case "credential_status_failed":
            case "credential_save_requested":
            case "credential_save_succeeded":
            case "credential_save_failed":
            case "profile_opened":
            case "profile_scroll_detected":
            case "profile_scroll_waiting_for_credentials":
            case "profile_scroll_blocked_credential_save":
            case "profile_scroll_blocked_no_credentials":
            case "clipboard_paste_requested_suap_username":
            case "clipboard_paste_requested_suap_password":
            case "clipboard_paste_requested_sigaa_username":
            case "clipboard_paste_requested_sigaa_password":
            case "profile_login_triggered":
            case "saved_credentials_read_started":
            case "saved_credentials_read_complete":
            case "saved_credentials_read_failed":
            case "saved_credentials_read_invalid":
            case "saved_credentials_loaded":
            case "saved_login_started":
            case "login_http_get_started":
            case "login_http_get_response":
            case "login_http_get_failed":
            case "login_csrf_accepted":
            case "login_csrf_missing":
            case "login_http_post_started":
            case "login_http_post_response":
            case "login_http_post_failed":
            case "login_http_authenticated":
            case "login_response_ignored":
            case "login_failed_no_credentials":
            case "login_failed_invalid_saved_username":
            case "login_failed_invalid_credentials":
            case "login_failed_verification_required":
            case "login_failed_no_internet":
            case "login_failed_timeout":
            case "login_failed_suap_unavailable":
            case "login_failed_unsafe_redirect":
            case "login_failed_unexpected_response":
            case "profile_request_started":
            case "profile_http_failed":
            case "profile_request_failed":
            case "profile_redirected_to_login":
            case "profile_registration_mismatch":
            case "profile_validated":
            case "profile_parse_failed":
            case "profile_parse_missing_fields":
            case "bulletin_http_failed":
            case "bulletin_request_failed":
            case "bulletin_redirected_to_login":
            case "bulletin_parsed":
            case "bulletin_parse_failed":
            case "bulletin_parse_table_missing":
            case "bulletin_parse_no_valid_subjects":
            case "bulletin_parse_incomplete_row":
            case "bulletin_parse_subject_name_missing":
            case "webview_login_confirmed":
            case "webview_credentials_rejected":
            case "webview_login_cancelled":
            case "webview_login_unconfirmed":
            case "webview_open_failed":
            case "sigaa_webview_open":
            case "sigaa_webview_page_started":
            case "sigaa_webview_page_finished":
            case "sigaa_webview_complete":
            case "sigaa_webview_destroy_begin":
            case "sigaa_webview_destroyed":
                return true;
            default:
                return false;
        }
    }

    private boolean isSuapDiagnosticRequest(String url, String headers) {
        return isOfficialSuapPage(url) && headers != null
            && headers.toLowerCase(java.util.Locale.ROOT).contains("x-suap-request:");
    }

    private String safeSuapRoute(String value) {
        if (!isOfficialSuapPage(value)) {
            return "challenge";
        }
        Uri uri = Uri.parse(value);
        String path = uri.getPath() == null ? "/" : uri.getPath();
        if (path.startsWith("/accounts/login")) {
            return "/accounts/login";
        }
        if (path.matches("/edu/aluno/[0-9]+/?")) {
            return "/edu/aluno/{matricula}";
        }
        if ("/".equals(path)) {
            return "/";
        }
        return "/outra-rota";
    }

    private String safeSuapResponseRoute(String headers) {
        String finalPath = headerValue(headers, "X-SUAP-Final-Path");
        if (!finalPath.startsWith("/") || finalPath.startsWith("//")) {
            return "unknown";
        }
        return safeSuapRoute("https://suap.ifal.edu.br" + finalPath);
    }

    private Throwable rootCause(Throwable error) {
        Throwable current = error;
        for (int depth = 0; depth < 8; depth++) {
            Throwable cause = current.getCause();
            if (cause == null || cause == current) {
                break;
            }
            current = cause;
        }
        return current;
    }

    private String safeSuapErrorType(Throwable error) {
        if (error instanceof java.net.SocketTimeoutException) {
            return "timeout";
        }
        if (error instanceof java.net.UnknownHostException) {
            return "dns";
        }
        if (error instanceof javax.net.ssl.SSLException) {
            return "tls";
        }
        if (error instanceof java.net.ConnectException) {
            return "connection";
        }
        if (error instanceof java.io.IOException) {
            return "io";
        }
        return "request";
    }

    private boolean isAllowedSuapWebViewUrl(String value) {
        try {
            Uri uri = Uri.parse(value);
            String host = uri.getHost();
            if (!"https".equalsIgnoreCase(uri.getScheme()) || host == null
                || (uri.getPort() != -1 && uri.getPort() != 443) || uri.getUserInfo() != null) {
                return false;
            }
            host = host.toLowerCase(java.util.Locale.ROOT);
            return "suap.ifal.edu.br".equals(host)
                || "gov.br".equals(host) || host.endsWith(".gov.br")
                || "hcaptcha.com".equals(host) || host.endsWith(".hcaptcha.com")
                || "recaptcha.net".equals(host) || host.endsWith(".recaptcha.net")
                || ("www.google.com".equals(host) && uri.getPath() != null
                    && uri.getPath().startsWith("/recaptcha/"))
                || "challenges.cloudflare.com".equals(host);
        } catch (Exception ignored) {
            return false;
        }
    }

    private boolean isOfficialSuapPage(String value) {
        try {
            Uri uri = Uri.parse(value);
            return "https".equalsIgnoreCase(uri.getScheme())
                && "suap.ifal.edu.br".equalsIgnoreCase(uri.getHost())
                && (uri.getPort() == -1 || uri.getPort() == 443)
                && uri.getUserInfo() == null;
        } catch (Exception ignored) {
            return false;
        }
    }

    private void openSigaaLoginWebView(long id, long metadataId, byte[] requestBody) {
        openSigaaWebView(id, metadataId, requestBody, false, false);
    }

    private void openSigaaMealsWebView(long id, long metadataId, byte[] requestBody, boolean confirmMeals) {
        openSigaaWebView(id, metadataId, requestBody, true, confirmMeals);
    }

    private void openSigaaWebView(
        long id, long metadataId, byte[] requestBody, boolean mealsFlow, boolean confirmMeals) {
        byte[] copiedBody = requestBody == null ? new byte[0] : requestBody.clone();
        if (requestBody != null) {
            Arrays.fill(requestBody, (byte) 0);
        }
        String username = null;
        String password = null;
        String mealUpdates = "[]";
        if (copiedBody.length > 0) {
            int separator = -1;
            for (int index = 0; index < copiedBody.length; index++) {
                if (copiedBody[index] == 0) {
                    separator = index;
                    break;
                }
            }
            if (separator <= 0 || separator == copiedBody.length - 1) {
                Arrays.fill(copiedBody, (byte) 0);
                runOnUiThread(() -> MakepadNative.onHttpResponse(
                    id, metadataId, 400, "", new byte[0]));
                return;
            }
            int secondSeparator = -1;
            if (mealsFlow) {
                for (int index = separator + 1; index < copiedBody.length; index++) {
                    if (copiedBody[index] == 0) {
                        secondSeparator = index;
                        break;
                    }
                }
            }
            int passwordEnd = secondSeparator > separator ? secondSeparator : copiedBody.length;
            username = new String(copiedBody, 0, separator, StandardCharsets.UTF_8);
            password = new String(copiedBody, separator + 1, passwordEnd - separator - 1, StandardCharsets.UTF_8);
            if (confirmMeals && secondSeparator <= separator) {
                Arrays.fill(copiedBody, (byte) 0);
                runOnUiThread(() -> MakepadNative.onHttpResponse(
                    id, metadataId, 400, "", new byte[0]));
                return;
            }
            if (confirmMeals && secondSeparator > separator) {
                String updates = new String(
                    copiedBody, secondSeparator + 1, copiedBody.length - secondSeparator - 1, StandardCharsets.UTF_8);
                org.json.JSONArray parsedUpdates = new org.json.JSONArray();
                for (String line : updates.split("\\n")) {
                    if (line.isEmpty()) {
                        continue;
                    }
                    int tab = line.indexOf('\t');
                    if (tab <= 0 || tab == line.length() - 1) {
                        Arrays.fill(copiedBody, (byte) 0);
                        MakepadNative.onHttpResponse(id, metadataId, 400, "", new byte[0]);
                        return;
                    }
                    String optionId = line.substring(0, tab);
                    String checked = line.substring(tab + 1);
                    if (!optionId.matches("[A-Za-z0-9_:.\\-]{1,128}")
                        || !("true".equals(checked) || "false".equals(checked))) {
                        Arrays.fill(copiedBody, (byte) 0);
                        MakepadNative.onHttpResponse(id, metadataId, 400, "", new byte[0]);
                        return;
                    }
                    try {
                        org.json.JSONObject item = new org.json.JSONObject();
                        item.put("id", optionId);
                        item.put("checked", Boolean.parseBoolean(checked));
                        parsedUpdates.put(item);
                    } catch (org.json.JSONException error) {
                        Arrays.fill(copiedBody, (byte) 0);
                        MakepadNative.onHttpResponse(id, metadataId, 400, "", new byte[0]);
                        return;
                    }
                }
                mealUpdates = parsedUpdates.toString();
            }
            Arrays.fill(copiedBody, (byte) 0);
        }
        final String loginUsername = username;
        final String loginPassword = password;
        final String requestedMealUpdates = mealUpdates;
        runOnUiThread(() -> {
            if (activityRoot == null || suapLoginWebView != null || sigaaLoginWebView != null) {
                Arrays.fill(copiedBody, (byte) 0);
                MakepadNative.onHttpRequestError(id, metadataId, "SIGAA login view is unavailable.");
                return;
            }
            sigaaLoginRequestId = id;
            sigaaLoginMetadataId = metadataId;
            sigaaLoginAuthenticated = false;
            sigaaLoginRejected = false;
            sigaaLoginCredentialsProvided = loginUsername != null && loginPassword != null;
            sigaaLoginSubmitStarted = false;
            sigaaLoginUsername = loginUsername;
            sigaaLoginPassword = loginPassword;
            sigaaMealFlow = mealsFlow;
            sigaaMealConfirm = confirmMeals;
            sigaaMealSubmitStarted = false;
            sigaaMealRequestFinished = false;
            sigaaMealUpdatesJson = requestedMealUpdates;
            appendDiagnostic("SUAP_AUTH: stage=sigaa_webview_open mode="
                + (mealsFlow ? "meals" : "login") + " credentials="
                + (sigaaLoginCredentialsProvided ? "present" : "absent"));

            LinearLayout overlay = new LinearLayout(this);
            overlay.setOrientation(LinearLayout.VERTICAL);
            overlay.setBackgroundColor(Color.WHITE);
            overlay.setElevation(suapDp(8));
            LinearLayout toolbar = new LinearLayout(this);
            toolbar.setOrientation(LinearLayout.HORIZONTAL);
            toolbar.setGravity(Gravity.CENTER_VERTICAL);
            toolbar.setPadding(suapDp(16), 0, suapDp(12), 0);
            toolbar.setBackgroundColor(Color.rgb(0, 91, 150));
            TextView title = new TextView(this);
            title.setText(mealsFlow ? "Refeitório SIGAA" : "Entrar no SIGAA oficial");
            title.setTextColor(Color.WHITE);
            title.setTextSize(16);
            title.setGravity(Gravity.CENTER_VERTICAL);
            toolbar.addView(title, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1));
            Button close = new Button(this);
            close.setText("Fechar");
            close.setTextColor(Color.WHITE);
            close.setBackgroundColor(Color.rgb(8, 127, 114));
            close.setOnClickListener(ignored -> completeSigaaLogin(
                sigaaLoginAuthenticated && !sigaaMealFlow));
            toolbar.addView(close, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.MATCH_PARENT));

            WebView webView = new WebView(this);
            sigaaLoginWebView = webView;
            webView.setBackgroundColor(Color.WHITE);
            // Keep SIGAA page rasterization off the Makepad OpenGL surface. This
            // avoids exhausting emulator/device tile memory while the portal is
            // presented as a full-screen native overlay.
            webView.setLayerType(View.LAYER_TYPE_SOFTWARE, null);
            WebSettings settings = webView.getSettings();
            settings.setJavaScriptEnabled(true);
            settings.setDomStorageEnabled(true);
            settings.setAllowFileAccess(false);
            settings.setAllowContentAccess(false);
            settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
            CookieManager cookieManager = CookieManager.getInstance();
            cookieManager.setAcceptCookie(true);
            cookieManager.setAcceptThirdPartyCookies(webView, false);
            webView.setWebViewClient(new WebViewClient() {
                @Override
                public void onPageStarted(WebView view, String url, android.graphics.Bitmap favicon) {
                    super.onPageStarted(view, url, favicon);
                    if (sigaaLoginWebView == view) {
                        appendDiagnostic("SUAP_AUTH: stage=sigaa_webview_page_started route="
                            + safeSigaaRoute(url));
                    }
                }
                @Override
                public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                    return !isAllowedSigaaWebViewUrl(request.getUrl().toString());
                }
                @Override
                public boolean shouldOverrideUrlLoading(WebView view, String url) {
                    return !isAllowedSigaaWebViewUrl(url);
                }
                @Override
                public void onPageFinished(WebView view, String url) {
                    super.onPageFinished(view, url);
                    if (!isOfficialSigaaPage(url)) {
                        return;
                    }
                    if (sigaaLoginWebView == view) {
                        appendDiagnostic("SUAP_AUTH: stage=sigaa_webview_page_finished route="
                            + safeSigaaRoute(url));
                    }
                    String detectLoginForm = "(function(){return !!document.querySelector('input[name=\\\"user.login\\\"]')"
                        + " && !!document.querySelector('input[name=\\\"user.senha\\\"]');})()";
                    view.evaluateJavascript(detectLoginForm, loginFormResult -> {
                        if (sigaaLoginWebView != view) {
                            return;
                        }
                        if ("true".equals(loginFormResult) && sigaaLoginCredentialsProvided) {
                            if (sigaaLoginSubmitStarted) {
                                sigaaLoginRejected = true;
                                title.setText("SIGAA não aceitou as credenciais salvas");
                                return;
                            }
                            if (sigaaLoginUsername == null || sigaaLoginPassword == null) {
                                sigaaLoginRejected = true;
                                return;
                            }
                            sigaaLoginSubmitStarted = true;
                            String safeUsername = org.json.JSONObject.quote(sigaaLoginUsername);
                            String safePassword = org.json.JSONObject.quote(sigaaLoginPassword);
                            String fillAndSubmit = "(function(){var u=document.querySelector('input[name=\\\"user.login\\\"]');"
                                + "var p=document.querySelector('input[name=\\\"user.senha\\\"]');"
                                + "if(!u||!p)return false;u.value=" + safeUsername + ";p.value=" + safePassword + ";"
                                + "u.dispatchEvent(new Event('input',{bubbles:true}));"
                                + "p.dispatchEvent(new Event('input',{bubbles:true}));"
                                + "var f=u.form||document.querySelector('form');if(!f)return false;f.submit();return true;})()";
                            view.evaluateJavascript(fillAndSubmit, submitResult -> {
                                if (sigaaLoginWebView == view && !"true".equals(submitResult)) {
                                    sigaaLoginRejected = true;
                                }
                            });
                            return;
                        }
                        if ("true".equals(loginFormResult) && sigaaLoginSubmitStarted) {
                            sigaaLoginRejected = true;
                            title.setText("SIGAA não aceitou as credenciais salvas");
                            if (sigaaMealFlow) {
                                completeSigaaLogin(false, "", 401);
                            }
                            return;
                        }
                        if (sigaaMealFlow) {
                            sigaaLoginAuthenticated = true;
                            runSigaaMealAutomation(view, title);
                            return;
                        }
                        String checkAuthenticated = "(function(){return !!document.body"
                            + " && location.pathname.indexOf('/sigaa/portais/discente/discente.jsf') >= 0"
                            + " && !document.querySelector('input[name=\\\"user.login\\\"],input[name=\\\"user.senha\\\"],input[type=password]')"
                            + " && !!document.body.innerText.trim();})()";
                        view.evaluateJavascript(checkAuthenticated, result -> {
                            if ("true".equals(result) && sigaaLoginWebView == view) {
                                sigaaLoginAuthenticated = true;
                                title.setText("Sessão SIGAA reconhecida");
                                close.setText("Concluir");
                            }
                        });
                    });
                }
            });
            overlay.addView(toolbar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, suapDp(56)));
            overlay.addView(webView, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1));
            sigaaLoginOverlay = overlay;
            activityRoot.addView(overlay, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
            webView.loadUrl("https://sigaa.ifal.edu.br/sigaa/verTelaLogin.do");
            if (mealsFlow) {
                new android.os.Handler(android.os.Looper.getMainLooper()).postDelayed(() -> {
                    if (sigaaLoginWebView == webView && sigaaMealFlow && !sigaaMealRequestFinished) {
                        completeSigaaLogin(true, "", 504);
                    }
                }, 45000);
            }
        });
    }

    private void runSigaaMealAutomation(WebView view, TextView title) {
        if (sigaaMealRequestFinished || sigaaLoginWebView != view) {
            return;
        }
        String updates = org.json.JSONObject.quote(sigaaMealUpdatesJson == null ? "[]" : sigaaMealUpdatesJson);
        String confirmRequested = sigaaMealConfirm ? "true" : "false";
        String submitStarted = sigaaMealSubmitStarted ? "true" : "false";
        String script = "(function(){"
            + "var portal='/sigaa/portais/discente/discente.jsf';"
            + "var table=document.querySelector('table.formulario');"
            + "var buttons=document.querySelectorAll('input[type=submit],button[type=submit]');var button=null;"
            + "for(var b=0;b<buttons.length;b++){var label=(buttons[b].value||buttons[b].innerText||buttons[b].textContent||'').trim();"
            + "if(label.toLowerCase()==='confirmar'){button=buttons[b];break;}}"
            + "if(table&&button&&table.closest('form')===button.closest('form')){"
            + "if(" + confirmRequested + "&&!" + submitStarted + "){"
            + "var updates=JSON.parse(" + updates + ");"
            + "for(var i=0;i<updates.length;i++){var cb=document.getElementById(updates[i].id);"
            + "if(!cb)return JSON.stringify({action:'missing',html:document.documentElement.outerHTML});"
            + "if(!cb.disabled){cb.checked=updates[i].checked;}}"
            + "button.click();return JSON.stringify({action:'submitted'});"
            + "}return JSON.stringify({action:'done',html:document.documentElement.outerHTML});"
            + "}"
            + "if(location.pathname.indexOf(portal)<0){location.href='https://sigaa.ifal.edu.br'+portal;"
            + "return JSON.stringify({action:'portal'});}"
            + "var form=document.getElementById('menu:form_menu_discente')||document.forms['menu:form_menu_discente'];"
            + "if(form){var action=null;var scripts=document.getElementsByTagName('script');"
            + "for(var i=0;i<scripts.length;i++){var m=scripts[i].innerHTML.match(/'([^']+#\\{\\s*comparecimentoRefeitorioMBean\\.iniciar\\s*\\})/);"
            + "if(m){action=m[1];break;}}"
            + "if(action&&form.elements['jscook_action']){form.elements['jscook_action'].value=action;form.submit();"
            + "return JSON.stringify({action:'menu'});}}"
            + "return JSON.stringify({action:'missing',html:document.documentElement.outerHTML});"
            + "})()";
        view.evaluateJavascript(script, result -> {
            if (sigaaLoginWebView != view || result == null) {
                return;
            }
            try {
                Object decoded = new org.json.JSONTokener(result).nextValue();
                if (!(decoded instanceof String)) {
                    return;
                }
                org.json.JSONObject response = new org.json.JSONObject((String) decoded);
                String action = response.optString("action", "missing");
                if ("submitted".equals(action)) {
                    sigaaMealSubmitStarted = true;
                    title.setText("Confirmando no SIGAA…");
                } else if ("done".equals(action)) {
                    sigaaMealRequestFinished = true;
                    title.setText(sigaaMealConfirm ? "Confirmação recebida" : "Datas carregadas");
                    completeSigaaLogin(true, response.optString("html", ""), 200);
                } else if ("missing".equals(action)) {
                    sigaaMealRequestFinished = true;
                    title.setText("Não foi possível abrir o refeitório");
                    completeSigaaLogin(true, response.optString("html", ""), 422);
                }
            } catch (Exception ignored) {
                sigaaMealRequestFinished = true;
                completeSigaaLogin(true, "", 422);
            }
        });
    }

    private boolean isAllowedSigaaWebViewUrl(String value) {
        try {
            Uri uri = Uri.parse(value);
            return "https".equalsIgnoreCase(uri.getScheme())
                && "sigaa.ifal.edu.br".equalsIgnoreCase(uri.getHost())
                && (uri.getPort() == -1 || uri.getPort() == 443)
                && uri.getUserInfo() == null;
        } catch (Exception ignored) {
            return false;
        }
    }

    private boolean isOfficialSigaaPage(String value) {
        return isAllowedSigaaWebViewUrl(value);
    }

    private String safeSigaaRoute(String value) {
        if (!isOfficialSigaaPage(value)) {
            return "challenge";
        }
        Uri uri = Uri.parse(value);
        String path = uri.getPath() == null ? "/" : uri.getPath();
        if ("/sigaa/verTelaLogin.do".equals(path)) {
            return "/sigaa/verTelaLogin.do";
        }
        if ("/sigaa/portais/discente/discente.jsf".equals(path)) {
            return "/sigaa/portais/discente/discente.jsf";
        }
        return "/sigaa/outra-rota";
    }

    private void completeSigaaLogin(boolean authenticated) {
        completeSigaaLogin(authenticated, null, 0);
    }

    private void completeSigaaLogin(boolean authenticated, String html, int requestedStatus) {
        WebView webView = sigaaLoginWebView;
        if (webView == null) {
            return;
        }
        long requestId = sigaaLoginRequestId;
        long metadataId = sigaaLoginMetadataId;
        View overlay = sigaaLoginOverlay;
        boolean credentialsRejected = sigaaLoginRejected;
        boolean mealsFlow = sigaaMealFlow;
        sigaaLoginWebView = null;
        sigaaLoginOverlay = null;
        authenticated = authenticated && sigaaLoginAuthenticated;
        sigaaLoginAuthenticated = false;
        sigaaLoginRejected = false;
        sigaaLoginCredentialsProvided = false;
        sigaaLoginSubmitStarted = false;
        sigaaLoginUsername = null;
        sigaaLoginPassword = null;
        sigaaMealFlow = false;
        sigaaMealConfirm = false;
        sigaaMealSubmitStarted = false;
        sigaaMealRequestFinished = false;
        sigaaMealUpdatesJson = null;
        sigaaLoginRequestId = 0;
        sigaaLoginMetadataId = 0;
        CookieManager.getInstance().flush();
        if (activityRoot != null && overlay != null) {
            activityRoot.removeView(overlay);
        }
        webView.stopLoading();
        webView.onPause();
        webView.setWebViewClient(null);
        webView.loadUrl("about:blank");
        new android.os.Handler(android.os.Looper.getMainLooper()).postDelayed(() -> {
            appendDiagnostic("SUAP_AUTH: stage=sigaa_webview_destroy_begin");
            if (webView.getParent() instanceof ViewGroup) {
                ((ViewGroup) webView.getParent()).removeView(webView);
            }
            webView.removeAllViews();
            webView.destroy();
            appendDiagnostic("SUAP_AUTH: stage=sigaa_webview_destroyed");
        }, 1000);
        byte[] responseBody = html != null
            ? html.getBytes(java.nio.charset.StandardCharsets.UTF_8)
            : authenticated ? "authenticated".getBytes(java.nio.charset.StandardCharsets.UTF_8) : new byte[0];
        int responseCode = mealsFlow && requestedStatus != 0
            ? requestedStatus : authenticated ? 200 : credentialsRejected ? 401 : 499;
        appendDiagnostic("SUAP_AUTH: stage=sigaa_webview_complete result="
            + (authenticated ? "authenticated" : credentialsRejected ? "rejected" : "cancelled")
            + " status=" + responseCode);
        MakepadNative.onHttpResponse(requestId, metadataId, responseCode, "", responseBody);
        Arrays.fill(responseBody, (byte) 0);
    }

    private int suapDp(float value) {
        return Math.round(value * getResources().getDisplayMetrics().density);
    }

    private void completeSuapLogin(boolean authenticated) {
        WebView webView = suapLoginWebView;
        if (webView == null) {
            return;
        }
        long requestId = suapLoginRequestId;
        long metadataId = suapLoginMetadataId;
        View overlay = suapLoginOverlay;
        suapLoginWebView = null;
        suapLoginOverlay = null;
        authenticated = authenticated && suapLoginAuthenticated;
        suapLoginAuthenticated = false;
        suapLoginCredentialsProvided = false;
        suapLoginSubmitStarted = false;
        suapLoginBulletinRequested = false;
        suapLoginCaptchaReported = false;
        suapLoginUsername = null;
        suapLoginLastProbeResult = null;
        boolean rejected = suapLoginRejected;
        suapLoginRejected = false;
        suapLoginRequestId = 0;
        suapLoginMetadataId = 0;
        CookieManager.getInstance().flush();
        boolean cookiesPresent = CookieManager.getInstance().getCookie("https://suap.ifal.edu.br") != null;
        appendDiagnostic("SUAP_AUTH: stage=cookie_flush_complete cookie_present=" + cookiesPresent);
        if (activityRoot != null && overlay != null) {
            activityRoot.removeView(overlay);
        }
        webView.stopLoading();
        webView.onPause();
        webView.setWebViewClient(null);
        webView.loadUrl("about:blank");
        // Match SIGAA teardown: clear the page, detach the view, then let
        // Chromium finish outstanding callbacks before destroying it.
        new android.os.Handler(android.os.Looper.getMainLooper())
            .postDelayed(() -> {
                appendDiagnostic("SUAP_AUTH: stage=webview_destroy_begin");
                if (webView.getParent() instanceof ViewGroup) {
                    ((ViewGroup) webView.getParent()).removeView(webView);
                }
                webView.removeAllViews();
                webView.destroy();
                appendDiagnostic("SUAP_AUTH: stage=webview_destroyed");
            }, 1000);
        int responseCode = authenticated ? 200 : rejected ? 401 : 499;
        appendDiagnostic("SUAP_AUTH: stage=webview_complete result="
            + (authenticated ? "authenticated" : rejected ? "rejected" : "cancelled")
            + " status=" + responseCode);
        byte[] responseBody = authenticated
            ? "authenticated".getBytes(java.nio.charset.StandardCharsets.UTF_8)
            : new byte[0];
        MakepadNative.onHttpResponse(requestId, metadataId, responseCode, "", responseBody);
    }'''
    source = replace_method(
        source,
        "public void requestHttp(",
        "public void openWebSocket(",
        request_method,
        "Android HTTP and SUAP login",
    )

    source = replace_once(
        source,
        "    public void onBackPressed() {\n"
        "        super.onBackPressed();\n"
        "        MakepadNative.onBackPressed();\n"
        "    }",
        "    public void onBackPressed() {\n"
        "        if (suapLoginWebView != null) {\n"
        "            if (suapLoginWebView.canGoBack()) {\n"
        "                suapLoginWebView.goBack();\n"
        "            } else {\n"
        "                completeSuapLogin(false);\n"
        "            }\n"
        "            return;\n"
        "        }\n"
        "        super.onBackPressed();\n"
        "        MakepadNative.onBackPressed();\n"
        "    }",
        "SUAP WebView back navigation",
    )
    source = replace_once(
        source,
        "    public void onBackPressed() {\n"
        "        if (suapLoginWebView != null) {\n"
        "            if (suapLoginWebView.canGoBack()) {\n"
        "                suapLoginWebView.goBack();\n"
        "            } else {\n"
        "                completeSuapLogin(false);\n"
        "            }\n"
        "            return;\n"
        "        }",
        "    public void onBackPressed() {\n"
        "        if (sigaaLoginWebView != null) {\n"
        "            if (sigaaLoginWebView.canGoBack()) {\n"
        "                sigaaLoginWebView.goBack();\n"
        "            } else {\n"
        "                completeSigaaLogin(false);\n"
        "            }\n"
        "            return;\n"
        "        }\n"
        "        if (suapLoginWebView != null) {\n"
        "            if (suapLoginWebView.canGoBack()) {\n"
        "                suapLoginWebView.goBack();\n"
        "            } else {\n"
        "                completeSuapLogin(false);\n"
        "            }\n"
        "            return;\n"
        "        }",
        "SIGAA WebView back navigation",
    )
    source = replace_once(
        source,
        "    protected void onDestroy() {\n"
        "        super.onDestroy();\n",
        "    protected void onDestroy() {\n"
        "        if (suapLoginWebView != null) {\n"
        "            completeSuapLogin(false);\n"
        "        }\n"
        "        super.onDestroy();\n",
        "SUAP WebView activity cleanup",
    )
    source = replace_once(
        source,
        "    protected void onDestroy() {\n"
        "        if (suapLoginWebView != null) {\n"
        "            completeSuapLogin(false);\n"
        "        }",
        "    protected void onDestroy() {\n"
        "        if (sigaaLoginWebView != null) {\n"
        "            completeSigaaLogin(false);\n"
        "        }\n"
        "        if (suapLoginWebView != null) {\n"
        "            completeSuapLogin(false);\n"
        "        }",
        "SIGAA WebView activity cleanup",
    )
    path.write_text(source, encoding="utf-8")


def patch_network(root):
    path = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadNetwork.java"
    source = path.read_text(encoding="utf-8")
    source = replace_once(
        source,
        "import android.os.AsyncTask;\n",
        "import android.os.AsyncTask;\nimport android.webkit.CookieManager;\n",
        "WebKit cookie manager import",
    )
    source = replace_once(
        source,
        "import java.util.concurrent.ExecutionException;\n",
        "import java.util.concurrent.ExecutionException;\n"
        "import java.util.concurrent.CountDownLatch;\n"
        "import java.util.concurrent.TimeUnit;\n",
        "cookie callback imports",
    )

    method = r'''public CompletableFuture<HttpResponse> performHttpRequest(String url, String method, String headers, byte[] body) {
        return CompletableFuture.supplyAsync(() -> {
            try {
                if (hasRequestHeader(headers, "X-SUAP-Request")) {
                    return performSuapRequest(url, method, headers, body);
                }
                if (hasRequestHeader(headers, "X-SIGAA-Request")) {
                    return performSigaaRequest(url, method, headers, body);
                }
                return performStandardRequest(url, method, headers, body);
            } catch (Exception error) {
                if (error instanceof InterruptedException) {
                    Thread.currentThread().interrupt();
                }
                throw new RuntimeException(error);
            }
        });
    }

    private HttpResponse performStandardRequest(String url, String method, String headers, byte[] body) throws IOException {
        HttpURLConnection connection = null;
        try {
            URL requestUrl = new URL(url);
            connection = (HttpURLConnection) requestUrl.openConnection();
            connection.setConnectTimeout(30000);
            connection.setReadTimeout(30000);
            connection.setRequestMethod(method);
            applyRequestHeaders(connection, headers, false);
            writeRequestBody(connection, method, body);
            int statusCode = connection.getResponseCode();
            byte[] responseBody = readBytesFromStream(
                statusCode >= 400 ? connection.getErrorStream() : connection.getInputStream()
            );
            return new HttpResponse(
                statusCode,
                getHeadersAsString(connection.getHeaderFields()),
                responseBody
            );
        } finally {
            if (connection != null) {
                connection.disconnect();
            }
        }
    }

    private HttpResponse performSuapRequest(String initialUrl, String initialMethod, String headers, byte[] initialBody)
        throws IOException, InterruptedException {
        return performAuthenticatedRequest(
            initialUrl, initialMethod, headers, initialBody, "suap.ifal.edu.br", "SUAP");
    }

    private HttpResponse performSigaaRequest(String initialUrl, String initialMethod, String headers, byte[] initialBody)
        throws IOException, InterruptedException {
        return performAuthenticatedRequest(
            initialUrl, initialMethod, headers, initialBody, "sigaa.ifal.edu.br", "SIGAA");
    }

    private HttpResponse performAuthenticatedRequest(
        String initialUrl, String initialMethod, String headers, byte[] initialBody, String host, String service)
        throws IOException, InterruptedException {
        URL currentUrl = new URL(initialUrl);
        String currentMethod = initialMethod;
        byte[] currentBody = initialBody;

        for (int redirectCount = 0; redirectCount <= 5; redirectCount++) {
            if (!isOfficialServiceUrl(currentUrl, host)) {
                throw new IOException("Authenticated " + service + " requests require the official HTTPS origin.");
            }

            HttpURLConnection connection = null;
            try {
                connection = (HttpURLConnection) currentUrl.openConnection();
                connection.setConnectTimeout(30000);
                connection.setReadTimeout(30000);
                connection.setInstanceFollowRedirects(false);
                connection.setRequestMethod(currentMethod);
                applyRequestHeaders(connection, headers, true);

                String cookies = CookieManager.getInstance().getCookie(currentUrl.toString());
                if (cookies != null && !cookies.isEmpty()) {
                    connection.setRequestProperty("Cookie", cookies);
                }
                writeRequestBody(connection, currentMethod, currentBody);

                int statusCode = connection.getResponseCode();
                storeResponseCookies(currentUrl.toString(), connection, service);

                if (isRedirect(statusCode)) {
                    String location = connection.getHeaderField("Location");
                    if (location != null && !location.isEmpty()) {
                        if (redirectCount == 5) {
                            throw new IOException("Too many redirects during " + service + " authentication.");
                        }
                        URL redirectedUrl = new URL(currentUrl, location);
                        if (!isOfficialServiceUrl(redirectedUrl, host)) {
                            throw new IOException(service + " redirected an authenticated request outside its HTTPS origin.");
                        }
                        if ((statusCode == 301 || statusCode == 302 || statusCode == 303)
                            && "POST".equalsIgnoreCase(currentMethod)) {
                            currentMethod = "GET";
                            currentBody = null;
                        }
                        currentUrl = redirectedUrl;
                        continue;
                    }
                }

                byte[] responseBody = readBytesFromStream(
                    statusCode >= 400 ? connection.getErrorStream() : connection.getInputStream()
                );
                String responseHeaders = getHeadersAsString(connection.getHeaderFields());
                String finalPath = currentUrl.getFile();
                if (finalPath == null || finalPath.isEmpty()) {
                    finalPath = "/";
                }
                String finalPathHeader = "SIGAA".equals(service)
                    ? "X-SIGAA-Final-Path: " : "X-SUAP-Final-Path: ";
                responseHeaders += finalPathHeader + finalPath + "\r\n";
                return new HttpResponse(statusCode, responseHeaders, responseBody);
            } finally {
                if (connection != null) {
                    connection.disconnect();
                }
            }
        }
        throw new IOException("Too many redirects during " + service + " authentication.");
    }

    private void applyRequestHeaders(HttpURLConnection connection, String headers, boolean suapRequest) {
        for (String headerPair : headers.split("\r\n")) {
            int separator = headerPair.indexOf(':');
            if (separator <= 0) {
                continue;
            }
            String key = headerPair.substring(0, separator).trim();
            String value = headerPair.substring(separator + 1).trim();
            if (suapRequest && (
                "X-SUAP-Request".equalsIgnoreCase(key)
                || "X-SIGAA-Request".equalsIgnoreCase(key)
                || "Cookie".equalsIgnoreCase(key)
            )) {
                continue;
            }
            connection.setRequestProperty(key, value);
        }
    }

    private void writeRequestBody(HttpURLConnection connection, String method, byte[] body) throws IOException {
        if (body != null && !"GET".equalsIgnoreCase(method) && !"HEAD".equalsIgnoreCase(method)) {
            connection.setDoOutput(true);
            try (OutputStream outputStream = connection.getOutputStream()) {
                outputStream.write(body);
            }
        }
    }

    private boolean hasRequestHeader(String headers, String requestedName) {
        for (String headerPair : headers.split("\r\n")) {
            int separator = headerPair.indexOf(':');
            if (separator > 0
                && requestedName.equalsIgnoreCase(headerPair.substring(0, separator).trim())) {
                return true;
            }
        }
        return false;
    }

    private boolean isOfficialSuapUrl(URL url) {
        return isOfficialServiceUrl(url, "suap.ifal.edu.br");
    }

    private boolean isOfficialSigaaUrl(URL url) {
        return isOfficialServiceUrl(url, "sigaa.ifal.edu.br");
    }

    private boolean isOfficialServiceUrl(URL url, String officialHost) {
        return "https".equalsIgnoreCase(url.getProtocol())
            && officialHost.equalsIgnoreCase(url.getHost())
            && (url.getPort() == -1 || url.getPort() == 443)
            && url.getUserInfo() == null;
    }

    private boolean isRedirect(int statusCode) {
        return statusCode == 301 || statusCode == 302 || statusCode == 303
            || statusCode == 307 || statusCode == 308;
    }

    private void storeResponseCookies(String url, HttpURLConnection connection, String service)
        throws IOException, InterruptedException {
        Map<String, List<String>> responseHeaders = connection.getHeaderFields();
        CookieManager cookieManager = CookieManager.getInstance();
        for (Map.Entry<String, List<String>> entry : responseHeaders.entrySet()) {
            String name = entry.getKey();
            if (name == null || !"Set-Cookie".equalsIgnoreCase(name) || entry.getValue() == null) {
                continue;
            }
            for (String cookie : entry.getValue()) {
                CountDownLatch saved = new CountDownLatch(1);
                cookieManager.setCookie(url, cookie, ignored -> saved.countDown());
                if (!saved.await(5, TimeUnit.SECONDS)) {
                    throw new IOException("Timed out while saving an official " + service + " cookie.");
                }
            }
        }
        cookieManager.flush();
    }''';
    source = replace_method(
        source,
        "public CompletableFuture<HttpResponse> performHttpRequest(",
        "private byte[] readBytesFromStream(",
        method,
        "HTTP request",
    )

    source = replace_once(
        source,
        "    private byte[] readBytesFromStream(InputStream inputStream) throws IOException {\n"
        "        ByteArrayOutputStream outputStream = new ByteArrayOutputStream();",
        "    private byte[] readBytesFromStream(InputStream inputStream) throws IOException {\n"
        "        if (inputStream == null) {\n"
        "            return new byte[0];\n"
        "        }\n"
        "        ByteArrayOutputStream outputStream = new ByteArrayOutputStream();",
        "empty HTTP response stream handling",
    )

    old_headers = r'''    private String getHeadersAsString(Map<String, List<String>> headers) {
        StringBuilder sb = new StringBuilder();
        for (Map.Entry<String, List<String>> entry : headers.entrySet()) {
            String key = entry.getKey();
            List<String> values = entry.getValue();
            for (String value : values) {
                sb.append(key).append(": ").append(value).append("\r\n");
            }
        }
        return sb.toString();
    }'''
    new_headers = r'''    private String getHeadersAsString(Map<String, List<String>> headers) {
        StringBuilder sb = new StringBuilder();
        for (Map.Entry<String, List<String>> entry : headers.entrySet()) {
            String key = entry.getKey();
            List<String> values = entry.getValue();
            if (key == null || values == null) {
                continue;
            }
            for (String value : values) {
                if (value != null) {
                    sb.append(key).append(": ").append(value).append("\r\n");
                }
            }
        }
        return sb.toString();
    }'''
    source = replace_once(source, old_headers, new_headers, "safe HTTP response header serialization")
    path.write_text(source, encoding="utf-8")


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: patch-makepad-android-suap-network.py MAKEPAD_ROOT")
    root = Path(sys.argv[1])
    patch_network(root)
    patch_activity(root)


if __name__ == "__main__":
    main()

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
        "import android.webkit.WebResourceRequest;\n"
        "import android.webkit.WebSettings;\n"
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
            openSuapLoginWebView(id, metadataId);
            return;
        }
        if ("sigaa-native://open-login".equals(url)) {
            openSigaaLoginWebView(id, metadataId, body);
            return;
        }
        try {
            MakepadNetwork network = new MakepadNetwork();
            CompletableFuture<HttpResponse> future = network.performHttpRequest(url, method, headers, body);
            future.thenAccept(response -> {
                runOnUiThread(() -> MakepadNative.onHttpResponse(
                    id, metadataId, response.getStatusCode(), response.getHeaders(), response.getBody()));
            }).exceptionally(ex -> {
                runOnUiThread(() -> MakepadNative.onHttpRequestError(id, metadataId, ex.toString()));
                return null;
            });
        } catch (Exception e) {
            MakepadNative.onHttpRequestError(id, metadataId, e.toString());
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
            } catch (Exception ignored) {
                return android.util.Pair.create(500, new byte[0]);
            } finally {
                Arrays.fill(copiedBody, (byte) 0);
            }
        }).thenAccept(response -> runOnUiThread(() -> {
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

    private void openSuapLoginWebView(long id, long metadataId) {
        runOnUiThread(() -> {
            if (activityRoot == null) {
                MakepadNative.onHttpRequestError(id, metadataId, "SUAP login view is unavailable.");
                return;
            }
            if (suapLoginWebView != null) {
                MakepadNative.onHttpRequestError(id, metadataId, "SUAP authentication is already open.");
                return;
            }
            suapLoginRequestId = id;
            suapLoginMetadataId = metadataId;
            suapLoginAuthenticated = false;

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
                    return !isAllowedSuapWebViewUrl(request.getUrl().toString());
                }

                @Override
                public boolean shouldOverrideUrlLoading(WebView view, String url) {
                    return !isAllowedSuapWebViewUrl(url);
                }

                @Override
                public void onPageFinished(WebView view, String url) {
                    super.onPageFinished(view, url);
                    if (!isOfficialSuapPage(url)) {
                        return;
                    }
                    String checkAuthenticated =
                        "(function(){return !!document.body"
                        + " && !document.querySelector('input[type=password],input[name=password]')"
                        + " && document.location.pathname.indexOf('/accounts/login') === -1"
                        + " && !!document.querySelector('a[href*=\"/accounts/logout\"],form[action*=\"/accounts/logout\"]');})()";
                    view.evaluateJavascript(checkAuthenticated, result -> {
                        if ("true".equals(result) && suapLoginWebView == view) {
                            suapLoginAuthenticated = true;
                            title.setText("Sessão SUAP reconhecida");
                            close.setText("Concluir");
                        }
                    });
                }
            });

            overlay.addView(toolbar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, suapDp(56)));
            overlay.addView(webView, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1));
            suapLoginOverlay = overlay;
            activityRoot.addView(overlay, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
            webView.loadUrl("https://suap.ifal.edu.br/accounts/login/");
        });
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
            if (webView.getParent() instanceof ViewGroup) {
                ((ViewGroup) webView.getParent()).removeView(webView);
            }
            webView.removeAllViews();
            webView.destroy();
        }, 1000);
        byte[] responseBody = html != null
            ? html.getBytes(java.nio.charset.StandardCharsets.UTF_8)
            : authenticated ? "authenticated".getBytes(java.nio.charset.StandardCharsets.UTF_8) : new byte[0];
        int responseCode = mealsFlow && requestedStatus != 0
            ? requestedStatus : authenticated ? 200 : credentialsRejected ? 401 : 499;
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
        suapLoginRequestId = 0;
        suapLoginMetadataId = 0;
        CookieManager.getInstance().flush();
        if (activityRoot != null && overlay != null) {
            activityRoot.removeView(overlay);
        }
        webView.stopLoading();
        webView.onPause();
        webView.setWebViewClient(null);
        // WebView callbacks can still be unwinding when the user closes the
        // overlay. Defer destruction until they have returned to Chromium.
        new android.os.Handler(android.os.Looper.getMainLooper())
            .postDelayed(webView::destroy, 500);
        byte[] responseBody = authenticated
            ? "authenticated".getBytes(java.nio.charset.StandardCharsets.UTF_8)
            : new byte[0];
        MakepadNative.onHttpResponse(requestId, metadataId, authenticated ? 200 : 499, "", responseBody);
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
        "        super.onDestroy();\n"
        "        MakepadNative.activityOnDestroy();\n"
        "    }",
        "    protected void onDestroy() {\n"
        "        if (suapLoginWebView != null) {\n"
        "            completeSuapLogin(false);\n"
        "        }\n"
        "        super.onDestroy();\n"
        "        MakepadNative.activityOnDestroy();\n"
        "    }",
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

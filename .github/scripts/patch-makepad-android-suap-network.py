#!/usr/bin/env python3
"""Add a cookie-sharing, redirect-safe SUAP HTTP adapter to Makepad Android."""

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
        'String[] parts = headerPair.split(":");',
        'String[] parts = headerPair.split(":", 2);',
        "HTTP request header parsing",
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
        URL currentUrl = new URL(initialUrl);
        String currentMethod = initialMethod;
        byte[] currentBody = initialBody;

        for (int redirectCount = 0; redirectCount <= 5; redirectCount++) {
            if (!isOfficialSuapUrl(currentUrl)) {
                throw new IOException("Authenticated SUAP requests require the official HTTPS origin.");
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
                storeResponseCookies(currentUrl.toString(), connection);

                if (isRedirect(statusCode)) {
                    String location = connection.getHeaderField("Location");
                    if (location != null && !location.isEmpty()) {
                        if (redirectCount == 5) {
                            throw new IOException("Too many redirects during SUAP authentication.");
                        }
                        URL redirectedUrl = new URL(currentUrl, location);
                        if (!isOfficialSuapUrl(redirectedUrl)) {
                            throw new IOException("SUAP redirected an authenticated request outside its HTTPS origin.");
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
                responseHeaders += "X-SUAP-Final-Path: " + finalPath + "\r\n";
                return new HttpResponse(statusCode, responseHeaders, responseBody);
            } finally {
                if (connection != null) {
                    connection.disconnect();
                }
            }
        }
        throw new IOException("Too many redirects during SUAP authentication.");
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
        return "https".equalsIgnoreCase(url.getProtocol())
            && "suap.ifal.edu.br".equalsIgnoreCase(url.getHost())
            && (url.getPort() == -1 || url.getPort() == 443)
            && url.getUserInfo() == null;
    }

    private boolean isRedirect(int statusCode) {
        return statusCode == 301 || statusCode == 302 || statusCode == 303
            || statusCode == 307 || statusCode == 308;
    }

    private void storeResponseCookies(String url, HttpURLConnection connection)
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
                    throw new IOException("Timed out while saving an official SUAP cookie.");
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
    patch_activity(root)
    patch_network(root)


if __name__ == "__main__":
    main()

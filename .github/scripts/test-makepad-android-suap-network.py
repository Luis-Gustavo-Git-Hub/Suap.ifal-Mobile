#!/usr/bin/env python3
"""Regression checks for the generated Android SUAP adapter patch."""

import importlib.util
import re
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
PATCH_PATH = ROOT / ".github/scripts/patch-makepad-android-suap-network.py"
SPEC = importlib.util.spec_from_file_location("suap_network_patch", PATCH_PATH)
PATCH = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PATCH)

TOOLING_PATH = ROOT / ".github/scripts/patch-makepad-android-tooling.py"
TOOLING_SPEC = importlib.util.spec_from_file_location("makepad_android_tooling_patch", TOOLING_PATH)
TOOLING = importlib.util.module_from_spec(TOOLING_SPEC)
TOOLING_SPEC.loader.exec_module(TOOLING)

VALIDATOR_PATH = ROOT / ".github/scripts/validate-makepad-screenshots.py"
VALIDATOR_SPEC = importlib.util.spec_from_file_location("makepad_screenshot_checks", VALIDATOR_PATH)
VALIDATOR = importlib.util.module_from_spec(VALIDATOR_SPEC)
VALIDATOR_SPEC.loader.exec_module(VALIDATOR)


ACTIVITY_STUB = """import android.widget.LinearLayout;
class MakepadActivity {
    private MakepadSurface view;
    public void onCreate() {
        ResizingLayout layout = new ResizingLayout(this);
        layout.addView(view);
        setContentView(layout);
    }
    public void requestHttp(long id, long metadataId, String url, String method, String headers, byte[] body) {}
    public void openWebSocket() {}
    public void onBackPressed() {
        super.onBackPressed();
        MakepadNative.onBackPressed();
    }
    protected void onDestroy() {
        super.onDestroy();
        appendDiagnostic("activity_onDestroy");
        MakepadNative.activityOnDestroy();
    }
}
"""

NETWORK_STUB = """import android.os.AsyncTask;
import java.io.IOException;
import java.io.InputStream;
import java.util.concurrent.ExecutionException;
import java.util.Map;
import java.util.List;
class MakepadNetwork {
    public CompletableFuture<HttpResponse> performHttpRequest(String url, String method, String headers, byte[] body) {
        return null;
    }
    private byte[] readBytesFromStream(InputStream inputStream) throws IOException {
        ByteArrayOutputStream outputStream = new ByteArrayOutputStream();
        return outputStream.toByteArray();
    }
    private String getHeadersAsString(Map<String, List<String>> headers) {
        StringBuilder sb = new StringBuilder();
        for (Map.Entry<String, List<String>> entry : headers.entrySet()) {
            String key = entry.getKey();
            List<String> values = entry.getValue();
            for (String value : values) {
                sb.append(key).append(": ").append(value).append("\\r\\n");
            }
        }
        return sb.toString();
    }
}
"""


class AndroidAdapterPatchTests(unittest.TestCase):
    def test_d8_receives_each_makepad_activity_anonymous_class(self):
        android_compile = (
            '            (compiled_java_classes_dir.join("MakepadActivity$1.class").to_str().unwrap()),\n'
            '            (compiled_java_classes_dir.join("MakepadActivity$2.class").to_str().unwrap()),\n'
            '            (compiled_java_classes_dir.join("MakepadNative.class").to_str().unwrap()),'
        )

        patched = TOOLING.patch_activity_d8_input(android_compile)
        self.assertIn('MakepadActivity$2.class', patched)
        self.assertIn('MakepadActivity$3.class', patched)
        self.assertIn('MakepadActivity$4.class', patched)
        self.assertLess(patched.index('MakepadActivity$3.class'), patched.index('MakepadActivity$4.class'))

    def test_prd_documents_the_legacy_suap_login_and_redacted_diagnostics(self):
        prd = (ROOT / "docs/PRD-RUST-MAKEPAD.md").read_text(encoding="utf-8")
        self.assertIn("GET de `/accounts/login/`", prd)
        self.assertIn("lê o CSRF e envia o POST URL-encoded", prd)
        self.assertIn("abre o WebView para a pessoa concluir verificações", prd)
        self.assertIn("Senha, matrícula, cookies, tokens e HTML não são gravados", prd)
        self.assertIn("parsers de perfil e boletim", prd)

    def test_suap_request_ids_are_unique(self):
        source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        request_ids = [
            int(value, 16)
            for value in __import__("re").findall(
                r"const (?:SUAP|SIGAA)_[A-Z0-9_]+_REQUEST_ID: u64 = (0x[0-9a-fA-F_]+);",
                source,
            )
        ]
        self.assertEqual(len(request_ids), len(set(request_ids)))

    def test_saved_suap_login_uses_the_legacy_form_and_safe_stage_diagnostics(self):
        source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        login = source.split("    fn begin_saved_login(", 1)[1].split(
            "    fn request_profile_data(", 1
        )[0]
        send_auth = source.split("    fn send_auth_request(", 1)[1].split(
            "    fn open_official_login(", 1
        )[0]
        auth_response = source.split("    fn handle_auth_response(", 1)[1].split(
            "    fn handle_bulletin_response(", 1
        )[0]
        self.assertIn("LoginFlow::begin", login)
        self.assertIn("self.send_auth_request(cx, request)", login)
        self.assertNotIn('"suap-native://open-login".to_owned()', login)
        self.assertIn("AuthMethod::Get => HttpMethod::GET", send_auth)
        self.assertIn("AuthMethod::Post => HttpMethod::POST", send_auth)
        self.assertIn("login_http_get_started", send_auth)
        self.assertIn("login_http_post_started", send_auth)
        self.assertIn("login_http_get_response", auth_response)
        self.assertIn("login_csrf_accepted", auth_response)
        self.assertIn("login_http_post_response", auth_response)
        self.assertIn("login_http_authenticated", auth_response)
        self.assertIn("auth_error_diagnostic", auth_response)
        self.assertIn("self.suap_webview_login_pending = true;", source)
        self.assertIn("|| self.suap_webview_login_pending", source)
        self.assertIn("fn record_suap_diagnostic", source)
        self.assertIn('record_suap_diagnostic(cx, "profile_parse_failed")', source)
        self.assertIn('record_suap_diagnostic(cx, "bulletin_parse_failed")', source)
        self.assertIn('record_suap_diagnostic(cx, "saved_credentials_read_started")', source)
        self.assertIn('record_suap_diagnostic(cx, "profile_login_triggered")', source)
        self.assertIn('record_suap_diagnostic(cx, "profile_scroll_detected")', source)
        self.assertIn('record_suap_diagnostic(cx, "profile_opened")', source)

        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
            activity.parent.mkdir(parents=True)
            activity.write_text(ACTIVITY_STUB, encoding="utf-8")
            PATCH.patch_activity(root)
            patched = activity.read_text(encoding="utf-8")

        self.assertIn("openSuapLoginWebView(id, metadataId, body)", patched)
        self.assertIn('appendDiagnostic("activity_onDestroy")', patched)
        self.assertIn("completeSuapLogin(false);", patched)
        self.assertIn("input[name=username],#id_username", patched)
        self.assertIn("input[name=password],#id_password", patched)
        self.assertIn("dispatchEvent(new Event('input'", patched)
        self.assertIn("f.requestSubmit()", patched)
        self.assertIn("f.submit()", patched)
        self.assertIn("stage=captcha_detected", patched)
        self.assertIn("overlay.setVisibility(View.INVISIBLE)", patched)
        self.assertIn("stage=challenge_page_shown", patched)
        self.assertIn("revealSuapLoginWebView()", patched)
        self.assertIn("stage=credentials_rejected", patched)
        self.assertIn("stage=bulletin_navigation", patched)
        self.assertIn("stage=bulletin_loaded", patched)
        self.assertIn("stage=page_commit_visible", patched)
        self.assertIn("stage=session_check_started", patched)
        self.assertIn("stage=session_check_result result=confirmed", patched)
        self.assertIn("stage=form_probe attempt=", patched)
        self.assertIn("suapLoginLastProbeResult", patched)
        self.assertIn("stage=webview_console_error", patched)
        self.assertIn("stage=credential_store_failed action=", patched)
        self.assertIn("stage=login_timeout last_route=", patched)
        self.assertIn("error_type=", patched)
        self.assertIn('"button_click"', patched)
        self.assertIn('"request_submit"', patched)
        self.assertIn('"native_submit"', patched)
        self.assertIn("+ submitMethod);", patched)
        self.assertIn("stage=http_complete", patched)
        self.assertIn('final_route=" + safeSuapResponseRoute(response.getHeaders())', patched)
        self.assertIn("safeSuapErrorType(cause)", patched)
        self.assertIn('String safeMethod = "POST".equalsIgnoreCase(method) ? "POST" : "GET";', patched)
        self.assertIn('" method=" + safeMethod + " error_type="', patched)
        self.assertIn("error_type=", patched)
        self.assertIn('return "timeout";', patched)
        self.assertIn('return "dns";', patched)
        self.assertIn('return "tls";', patched)
        self.assertIn('return "connection";', patched)
        self.assertIn('"suap-native://diagnostic/"', patched)
        self.assertIn("isAllowedSuapDiagnosticStage(stage)", patched)
        self.assertIn("stage=credential_store_complete action=", patched)
        self.assertIn('case "profile_parse_failed":', patched)
        self.assertIn('case "bulletin_parse_failed":', patched)
        rust_stages = set(
            re.findall(r'record_suap_diagnostic\(cx, "([a-z0-9_]+)"\)', source)
        )
        rust_stages.update(
            {
                "bulletin_parse_table_missing",
                "bulletin_parse_no_valid_subjects",
                "bulletin_parse_incomplete_row",
                "bulletin_parse_subject_name_missing",
            }
        )
        auth_error_mapper = source.split("fn auth_error_diagnostic(", 1)[1].split(
            "#[derive(Clone, Copy)]", 1
        )[0]
        rust_stages.update(re.findall(r'=> "([a-z0-9_]+)"', auth_error_mapper))
        allowlist = patched.split("private boolean isAllowedSuapDiagnosticStage", 1)[1].split(
            "private boolean isSuapDiagnosticRequest", 1
        )[0]
        allowed_stages = set(re.findall(r'case "([a-z0-9_]+)":', allowlist))
        self.assertTrue(rust_stages.issubset(allowed_stages), rust_stages - allowed_stages)
        self.assertTrue(
            {
                "credential_status_available",
                "credential_status_missing",
                "credential_status_failed",
                "profile_scroll_blocked_no_credentials",
            }.issubset(allowed_stages)
        )
        self.assertIn("safeSuapRoute(url)", patched)
        diagnostic_lines = [line for line in patched.splitlines() if "appendDiagnostic(" in line]
        self.assertGreaterEqual(len(diagnostic_lines), 15)
        for line in diagnostic_lines:
            for sensitive in (
                "loginUsername",
                "loginPassword",
                "getCookie(",
                "getBody()",
                "document.documentElement",
                "message.message()",
                "cookie=",
                "password=",
            ):
                self.assertNotIn(sensitive, line)

    def test_profile_control_finder_targets_inputs_and_save_button(self):
        width, height, channels = 120, 240, 3
        pixels = bytearray([244, 246, 248] * width * height)

        def fill_rectangle(x_start, y_start, x_end, y_end, color):
            for y in range(y_start, y_end):
                for x in range(x_start, x_end):
                    offset = (y * width + x) * channels
                    pixels[offset : offset + channels] = bytes(color)

        fill_rectangle(8, 60, 112, 80, (241, 245, 248))
        fill_rectangle(8, 105, 112, 125, (241, 245, 248))
        fill_rectangle(8, 150, 112, 170, (0, 91, 150))

        self.assertEqual(
            VALIDATOR.find_profile_credential_controls_from_pixels(
                width, height, channels, pixels
            ),
            (60, 69, 60, 114, 60, 159),
        )

    def test_profile_save_action_does_not_start_suap_authentication(self):
        source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        save_action = source.split("    fn save_credentials(", 1)[1].split(
            "    fn request_saved_credentials(", 1
        )[0]
        self.assertIn("suap-native://credentials/save", save_action)
        self.assertNotIn("LoginFlow::begin", save_action)
        self.assertNotIn("send_auth_request", save_action)
        self.assertNotIn("SUAP_ORIGIN", save_action)

    def test_profile_login_diagnostic_funnel_tracks_each_safe_transition(self):
        source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        adapter = (ROOT / ".github/scripts/patch-makepad-android-suap-network.py").read_text(
            encoding="utf-8"
        )
        expected_stages = (
            "profile_opened",
            "credential_status_requested",
            "credential_status_available",
            "credential_status_missing",
            "credential_save_requested",
            "credential_save_succeeded",
            "profile_scroll_detected",
            "profile_login_triggered",
            "saved_credentials_read_started",
            "saved_credentials_read_complete",
            "saved_login_started",
            "login_failed_invalid_saved_username",
            "login_http_get_started",
            "login_http_get_response",
            "login_http_get_failed",
            "login_csrf_accepted",
            "login_csrf_missing",
            "login_http_post_started",
            "login_http_post_response",
            "login_http_post_failed",
            "login_http_authenticated",
            "login_response_ignored",
            "login_failed_invalid_credentials",
            "login_failed_verification_required",
            "webview_login_confirmed",
            "webview_credentials_rejected",
            "profile_request_started",
            "profile_validated",
        )
        for stage in expected_stages:
            self.assertIn(stage, source)
            self.assertIn(f'case "{stage}":', adapter)
        trigger = source.split("    fn trigger_profile_login_on_scroll(", 1)[1].split(
            "    fn start_pending_profile_login(", 1
        )[0]
        self.assertIn("profile_scroll_diagnostic_logged", trigger)
        self.assertIn("profile_scroll_block_reason_logged", trigger)
        save_response = source.split(
            "request_id == LiveId(SUAP_CREDENTIAL_SAVE_REQUEST_ID)", 1
        )[1].split(
            "else if request_id == LiveId(SUAP_CREDENTIAL_LOAD_REQUEST_ID)", 1
        )[0]
        self.assertNotIn("start_pending_profile_login(cx)", save_response)
        self.assertIn("self.profile_scroll_pending = false;", save_response)

    def test_suap_save_response_hides_keyboard_and_explains_cleared_password(self):
        source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        save_response = source.split(
            "request_id == LiveId(SUAP_CREDENTIAL_SAVE_REQUEST_ID)", 1
        )[1].split(
            "else if request_id == LiveId(SUAP_CREDENTIAL_LOAD_REQUEST_ID)", 1
        )[0]
        normalized_response = " ".join(save_response.split())
        self.assertIn("cx.hide_text_ime();", normalized_response)
        self.assertIn("cx.set_key_focus(Area::Empty);", normalized_response)
        self.assertIn(
            "Senha salva com proteção do Android; campo limpo por segurança.",
            normalized_response,
        )
        self.assertIn(
            "Deslize para cima para continuar abaixo e conectar ao SUAP.",
            normalized_response,
        )
        self.assertIn("self.login_password.clear();", normalized_response)
        self.assertIn("self.ui.widget(id!(profile_page)).redraw(cx);", normalized_response)
        self.assertIn("cx.redraw_all();", normalized_response)
        self.assertLess(
            normalized_response.index("cx.hide_text_ime();"),
            normalized_response.index("self.login_password.clear();"),
        )
        self.assertLess(
            normalized_response.index("cx.set_key_focus(Area::Empty);"),
            normalized_response.index("self.login_password.clear();"),
        )

    def test_credentials_are_keystore_encrypted_and_local_only(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
            activity.parent.mkdir(parents=True)
            activity.write_text(ACTIVITY_STUB, encoding="utf-8")

            PATCH.patch_activity(root)
            patched = activity.read_text(encoding="utf-8")

        self.assertIn('Cipher.getInstance("AES/GCM/NoPadding")', patched)
        self.assertIn('KeyStore.getInstance("AndroidKeyStore")', patched)
        self.assertIn('new File(getFilesDir(), "suap_secure")', patched)
        self.assertIn('credentialsUrl(service, "save").equals(url)', patched)
        self.assertIn('credentialsUrl(service, "load").equals(url)', patched)
        self.assertIn("Os.rename(temporary.getAbsolutePath(), destination.getAbsolutePath())", patched)
        self.assertNotIn("class SuapLocalResponse", patched)
        self.assertLess(
            patched.index("handleSuapCredentialsRequest(id, metadataId, url, body)"),
            patched.index("new MakepadNetwork()"),
        )
        self.assertNotIn("Log.", patched[patched.index("private void handleSuapCredentialsRequest"):])

    def test_suap_and_sigaa_credentials_use_distinct_keystore_vaults(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
            activity.parent.mkdir(parents=True)
            activity.write_text(ACTIVITY_STUB, encoding="utf-8")

            PATCH.patch_activity(root)
            patched = activity.read_text(encoding="utf-8")

        self.assertIn('"suap_mobile_credentials_v1"', patched)
        self.assertIn('"sigaa_mobile_credentials_v1"', patched)
        self.assertIn('return "SIGAA".equals(service) ? sigaaCredentialsMagic : suapCredentialsMagic;', patched)
        self.assertIn('private static final String sigaaCredentialsMagic = "SIGA";', patched)
        self.assertIn('"SIGAA".equals(service) ? "sigaa-credentials.bin" : "credentials.bin"', patched)
        self.assertIn('"sigaa-native://credentials/"', patched)
        self.assertIn('"sigaa-native://open-login".equals(url)', patched)
        self.assertNotIn("Log.", patched[patched.index("private void handleSigaaCredentialsRequest"):])

    def test_sigaa_credentials_save_does_not_start_login(self):
        source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        save_action = source.split("    fn save_sigaa_credentials(", 1)[1].split(
            "    fn save_credentials(", 1
        )[0]

        self.assertIn('"sigaa-native://credentials/save".to_owned()', save_action)
        self.assertNotIn("open_official_sigaa_login", save_action)
        self.assertNotIn("start_official_sigaa_webview", save_action)
        self.assertIn("Login só começa quando você tocar em Entrar no SIGAA.", source)
        self.assertIn("Aguarde a verificação do armazenamento protegido.", save_action)
        login_action = source.split("    fn open_official_sigaa_login(", 1)[1].split(
            "    fn start_official_sigaa_webview(", 1
        )[0]
        self.assertIn("if self.sigaa_credential_status_pending", login_action)

    def test_sigaa_save_response_releases_keyboard_before_clearing_password(self):
        source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        save_response = source.split(
            "} else if request_id == LiveId(SIGAA_CREDENTIAL_SAVE_REQUEST_ID) {", 1
        )[1].split(
            "} else if request_id == LiveId(SIGAA_CREDENTIAL_LOGIN_LOAD_REQUEST_ID) {", 1
        )[0]
        normalized_response = " ".join(save_response.split())
        hide_ime = "cx.hide_text_ime();"
        clear_focus = "cx.set_key_focus(Area::Empty);"
        password_clear = '.text_input(id!(profile_sigaa_password_input)) .set_text(cx, "");'
        button_enable = ".button(id!(profile_sigaa_save_button)) .set_enabled(cx, true);"
        button_restore = ".button(id!(profile_sigaa_save_button)) .set_visible(cx, true);"
        button_text = '.button(id!(profile_sigaa_save_button)) .set_text(cx, "Salvar credenciais SIGAA");'
        profile_redraw = ".widget(id!(profile_page)).redraw(cx);"
        for expected in (
            hide_ime,
            clear_focus,
            password_clear,
            button_enable,
            button_restore,
            button_text,
            profile_redraw,
            "cx.redraw_all();",
        ):
            self.assertIn(expected, normalized_response)
        self.assertLess(normalized_response.index(hide_ime), normalized_response.index(password_clear))
        self.assertLess(normalized_response.index(clear_focus), normalized_response.index(password_clear))
        self.assertNotIn("button visible=", normalized_response)

    def test_sigaa_saved_login_is_quoted_and_rejection_is_distinguished_from_cancel(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
            activity.parent.mkdir(parents=True)
            activity.write_text(ACTIVITY_STUB, encoding="utf-8")

            PATCH.patch_activity(root)
            patched = activity.read_text(encoding="utf-8")

        self.assertIn("openSigaaLoginWebView(id, metadataId, body)", patched)
        self.assertIn("org.json.JSONObject.quote(sigaaLoginUsername)", patched)
        self.assertIn("org.json.JSONObject.quote(sigaaLoginPassword)", patched)
        self.assertIn("sigaaLoginSubmitStarted", patched)
        self.assertIn("mealsFlow && requestedStatus != 0", patched)
        self.assertIn("sigaaLoginPassword = null", patched)

    def test_android_scroll_bridge_does_not_depend_on_a_stale_page_hit_rectangle(self):
        rust_source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        scroll_handler = rust_source.split("    fn handle_touch_scroll(", 1)[1].split(
            "}\n\nimpl MatchEvent", 1
        )[0]

        self.assertIn("touches_bottom_navigation", scroll_handler)
        self.assertIn("if page.visible() && !touches_bottom_navigation", scroll_handler)
        self.assertIn("tab_profile", scroll_handler)

    def test_rust_cache_uses_android_private_database_directory(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
            activity.parent.mkdir(parents=True)
            activity.write_text(ACTIVITY_STUB, encoding="utf-8")

            PATCH.patch_activity(root)
            patched = activity.read_text(encoding="utf-8")

        path_handler = patched.split('if ("suap-native://storage/path".equals(url))', 1)[1].split(
            'if (url != null && url.startsWith("suap-native://credentials/")', 1
        )[0]
        self.assertIn('getDatabasePath("suap-mobile-cache.sqlite")', path_handler)
        self.assertIn("private database directory unavailable", path_handler)
        self.assertIn("Arrays.fill(path, (byte) 0)", path_handler)
        self.assertLess(patched.index('if ("suap-native://storage/path"'), patched.index("new MakepadNetwork()"))

    def test_document_download_is_scoped_validated_and_saved_to_downloads(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
            activity.parent.mkdir(parents=True)
            activity.write_text(ACTIVITY_STUB, encoding="utf-8")

            PATCH.patch_activity(root)
            patched = activity.read_text(encoding="utf-8")

        self.assertIn('"suap-native://documents/download".equals(url)', patched)
        self.assertIn("import java.net.URL;", patched)
        self.assertIn('"https".equalsIgnoreCase(url.getProtocol())', patched)
        self.assertIn('"suap.ifal.edu.br".equalsIgnoreCase(url.getHost())', patched)
        self.assertIn("MediaStore.Downloads.EXTERNAL_CONTENT_URI", patched)
        self.assertIn('Environment.DIRECTORY_DOWNLOADS + "/SUAP"', patched)
        self.assertIn("MediaStore.MediaColumns.IS_PENDING", patched)
        self.assertIn("fileBytes.length > 52428800", patched)
        self.assertIn("hasPdfHeader(fileBytes)", patched)
        self.assertIn("Intent.ACTION_VIEW", patched)
        self.assertIn("safe.lastIndexOf('\\\\')", patched)
        self.assertNotIn("Log.", patched[patched.index("handleSuapDocumentDownloadRequest"):])

        rust_source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        helper = rust_source.split("fn suap_document_download_payload(", 1)[1].split(
            "\nfn subject_classes_content", 1
        )[0]
        self.assertIn("is_official_suap_url(url)", helper)
        self.assertIn(r"url.contains(['\r', '\n', '\0'])", helper)
        self.assertIn("payload.push(0)", helper)

    def test_bulletin_pdf_export_is_written_and_opened_from_downloads(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
            activity.parent.mkdir(parents=True)
            activity.write_text(ACTIVITY_STUB, encoding="utf-8")

            PATCH.patch_activity(root)
            patched = activity.read_text(encoding="utf-8")

        self.assertIn('"suap-native://documents/export-bulletin".equals(url)', patched)
        self.assertIn("import android.graphics.pdf.PdfDocument;", patched)
        self.assertIn("new android.graphics.pdf.PdfDocument()", patched)
        self.assertIn("bodyPaint.breakText", patched)
        self.assertIn('"application/pdf"', patched)
        self.assertIn('Environment.DIRECTORY_DOWNLOADS + "/SUAP"', patched)
        self.assertIn("openDownloadedFile(exportedPdf, \"application/pdf\")", patched)
        self.assertIn("document.close()", patched)
        self.assertNotIn("Log.", patched[patched.index("handleSuapBulletinExportRequest"):])

    def test_notice_attachment_label_uses_runtime_visibility_not_live_field(self):
        source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        selector = source.split(
            "notice_attachment_selection = <Label> {", 1
        )[1].split("\n                            }", 1)[0]
        self.assertNotIn("visible:", selector)

    def test_passive_schedule_and_notice_renders_do_not_fetch_documents(self):
        source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        schedule = source.split("    fn render_schedule(", 1)[1].split(
            "    fn step_subject_selection(", 1
        )[0]
        notices = source.split("    fn render_notices(", 1)[1].split(
            "    fn render_notice_detail(", 1
        )[0]
        materials = source.split("    fn render_subject_materials(", 1)[1].split(
            "    fn step_material_selection(", 1
        )[0]
        self.assertNotIn("fetch_notice_detail", schedule)
        self.assertNotIn("fetch_subject_materials", schedule)
        self.assertNotIn("fetch_subject_classes", schedule)
        self.assertNotIn("fetch_notice_detail", notices)
        self.assertNotIn("fetch_subject_materials", materials)
        self.assertNotIn("fetch_subject_classes", materials)

    def test_android_smoke_resets_profile_scroll_before_measuring_it(self):
        script = (ROOT / ".github/scripts/makepad-android-smoke.sh").read_text(
            encoding="utf-8"
        )
        reset = script.index('for reset_attempt in $(seq 1 3); do')
        baseline = script.index('profile_entry_screen="$workspace/artifacts/')
        swipe_check = script.index('--check-scroll "$profile_entry_screen"')
        self.assertLess(reset, baseline)
        self.assertLess(baseline, swipe_check)
        self.assertIn(
            'adb_input swipe "$scroll_x" "$scroll_end_y" "$scroll_x" "$scroll_start_y" 600',
            script[reset:baseline],
        )

    def test_webview_stays_open_until_login_is_explicitly_completed(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
            activity.parent.mkdir(parents=True)
            activity.write_text(ACTIVITY_STUB, encoding="utf-8")

            PATCH.patch_activity(root)
            patched = activity.read_text(encoding="utf-8")

        self.assertIn("completeSuapLogin(suapLoginAuthenticated)", patched)
        self.assertIn("accounts/logout", patched)
        self.assertIn("form[action*", patched)
        self.assertIn('title.setText("Sessão SUAP reconhecida")', patched)
        self.assertIn('close.setText("Concluir")', patched)
        self.assertIn('completeSuapLogin(true);', patched)
        auto_completion = patched.split("if (suapLoginCredentialsProvided) {", 1)[1].split(
            "} else {", 1
        )[0]
        manual_completion = patched.split('title.setText("Sessão SUAP reconhecida")', 1)[1]
        self.assertIn("completeSuapLogin(true);", auto_completion)
        self.assertNotIn("completeSuapLogin(true);", manual_completion)

    def test_suap_webview_teardown_clears_and_detaches_before_destroy(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
            activity.parent.mkdir(parents=True)
            activity.write_text(ACTIVITY_STUB, encoding="utf-8")

            PATCH.patch_activity(root)
            patched = activity.read_text(encoding="utf-8")

        suap_teardown = patched.split(
            "private void completeSuapLogin(boolean authenticated)", 1
        )[1]
        self.assertIn('webView.loadUrl("about:blank")', suap_teardown)
        self.assertIn('new android.os.Handler(android.os.Looper.getMainLooper())', suap_teardown)
        self.assertIn('((ViewGroup) webView.getParent()).removeView(webView);', suap_teardown)
        self.assertIn('webView.removeAllViews();', suap_teardown)
        self.assertIn('webView.destroy();', suap_teardown)
        self.assertIn('stage=webview_destroy_begin', suap_teardown)
        self.assertIn('stage=webview_destroyed', suap_teardown)
        self.assertIn('}, 1000);', suap_teardown)

    def test_android_smoke_captures_diagnostics_after_opening_suap_webview(self):
        script = (ROOT / ".github/scripts/makepad-android-smoke.sh").read_text(
            encoding="utf-8"
        )
        opened = script.index("--check-login-webview")
        diagnostic_refresh = script.index(
            "refresh_diagnostics 'SUAP_AUTH: stage=webview_open mode=manual'"
        )
        close = script.index('adb_input tap "$close_x" "$close_y"')
        teardown_refresh = script.index(
            "refresh_diagnostics 'SUAP_AUTH: stage=webview_destroyed'"
        )
        self.assertLess(opened, diagnostic_refresh)
        self.assertLess(diagnostic_refresh, close)
        self.assertLess(close, teardown_refresh)
        self.assertIn("capture_diagnostics_snapshot", script)
        self.assertIn("read_all_diagnostics", script)
        self.assertIn("suap-mobile-diagnostics-*.txt", script)
        self.assertIn('candidate_size" -ge "$current_size', script)

    def test_sigaa_login_uses_an_isolated_official_origin_and_session_result(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
            activity.parent.mkdir(parents=True)
            activity.write_text(ACTIVITY_STUB, encoding="utf-8")

            PATCH.patch_activity(root)
            patched = activity.read_text(encoding="utf-8")

        self.assertIn('"sigaa-native://open-login".equals(url)', patched)
        self.assertIn('"sigaa.ifal.edu.br".equalsIgnoreCase(uri.getHost())', patched)
        self.assertIn("/sigaa/portais/discente/discente.jsf", patched)
        self.assertIn("CookieManager.getInstance().flush();", patched)
        self.assertIn("sigaaLoginAuthenticated && !sigaaMealFlow", patched)
        self.assertIn("completeSigaaLogin(false)", patched)
        self.assertIn("mealsFlow && requestedStatus != 0", patched)
        self.assertIn("sigaaLoginWebView = null", patched)
        self.assertIn("webView.setLayerType(View.LAYER_TYPE_SOFTWARE, null)", patched)
        self.assertIn('webView.loadUrl("about:blank")', patched)
        self.assertIn('webView.getParent() instanceof ViewGroup', patched)
        self.assertIn("webView.removeAllViews();", patched)
        self.assertIn("safeSigaaRoute(url)", patched)
        self.assertIn("stage=sigaa_webview_open mode=", patched)
        self.assertIn("stage=sigaa_webview_destroyed", patched)
        allowed_stages = patched.split("private boolean isAllowedSuapDiagnosticStage", 1)[1].split(
            "private boolean isSuapDiagnosticRequest", 1
        )[0]
        for stage in (
            "sigaa_webview_open",
            "sigaa_webview_page_started",
            "sigaa_webview_page_finished",
            "sigaa_webview_complete",
            "sigaa_webview_destroy_begin",
            "sigaa_webview_destroyed",
        ):
            self.assertIn(f'case "{stage}":', allowed_stages)
        rust_source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        self.assertIn('HttpRequest::new("sigaa-native://open-login"', rust_source)
        self.assertIn("SIGAA_WEBVIEW_REQUEST_ID", rust_source)
        self.assertIn("Sessão SIGAA reconhecida neste dispositivo.", rust_source)

    def test_sigaa_meal_flow_keeps_explicit_user_confirmation_and_native_parsing(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            activity = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadActivity.java"
            activity.parent.mkdir(parents=True)
            activity.write_text(ACTIVITY_STUB, encoding="utf-8")

            PATCH.patch_activity(root)
            patched = activity.read_text(encoding="utf-8")

        self.assertIn('"sigaa-native://open-meals".equals(url)', patched)
        self.assertIn('"sigaa-native://confirm-meals".equals(url)', patched)
        self.assertIn("runSigaaMealAutomation(view, title)", patched)
        self.assertIn("button.click();return JSON.stringify({action:'submitted'})", patched)
        self.assertIn("document.getElementById(updates[i].id)", patched)
        self.assertIn("completeSigaaLogin(true, response.optString(\"html\", \"\"), 200)", patched)
        self.assertIn("completeSigaaLogin(true, \"\", 504)", patched)
        self.assertIn('"sigaa-native://open-meals"', (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8"))

        rust_source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        self.assertIn("parse_meal_options(&html)", rust_source)
        self.assertIn("meal_confirmation_succeeded(&html)", rust_source)
        self.assertIn("Confirmar marcações no SIGAA", rust_source)
        self.assertIn("self.request_sigaa_meal_credentials(cx, true)", rust_source)

    def test_sigaa_authenticated_requests_keep_redirects_and_cookies_on_sigaa_origin(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            network = root / "tools/cargo_makepad/src/android/java/dev/makepad/android/MakepadNetwork.java"
            network.parent.mkdir(parents=True)
            network.write_text(NETWORK_STUB, encoding="utf-8")

            PATCH.patch_network(root)
            patched = network.read_text(encoding="utf-8")

        self.assertIn('hasRequestHeader(headers, "X-SIGAA-Request")', patched)
        self.assertIn('"sigaa.ifal.edu.br", "SIGAA"', patched)
        self.assertIn('isOfficialServiceUrl(redirectedUrl, host)', patched)
        self.assertIn('"X-SIGAA-Final-Path: "', patched)
        self.assertIn('"X-SIGAA-Request".equalsIgnoreCase(key)', patched)
        self.assertIn('getCookie(currentUrl.toString())', patched)
        self.assertIn('setCookie(url, cookie', patched)
        self.assertIn('isOfficialServiceUrl(url, "sigaa.ifal.edu.br")', patched)

    def test_sigaa_meal_profile_supports_a_full_month_of_options(self):
        rust_source = (ROOT / "rust/mobile-app/src/main.rs").read_text(encoding="utf-8")
        for index in range(31):
            self.assertEqual(
                rust_source.count(f"sigaa_meal_option_{index} = <QuickAction>"), 1
            )
            self.assertEqual(rust_source.count(f"id!(sigaa_meal_option_{index}),"), 2)
        self.assertIn("Ok(options) if options.len() <= 31", rust_source)
        self.assertIn("mais de 31 datas", rust_source)

    def test_android_smoke_opens_sigaa_after_suap_teardown_without_saved_credentials(self):
        smoke = (ROOT / ".github/scripts/makepad-android-smoke.sh").read_text(
            encoding="utf-8"
        )
        close_webview = smoke.index('after closing SUAP login WebView')
        dismiss_keyboard = smoke.index('adb_input keyevent 4', close_webview)
        sigaa_controls = smoke.index('Open SIGAA only after the SUAP WebView', dismiss_keyboard)
        self.assertLess(dismiss_keyboard, sigaa_controls)
        self.assertIn(
            'assert_app_foreground "after dismissing the Profile keyboard"',
            smoke[dismiss_keyboard:sigaa_controls],
        )
        sigaa_action = smoke.index('--find-profile-sigaa-login')
        sigaa_webview = smoke.index('--check-sigaa-login-webview')
        sigaa_webview_closed = smoke.index('after closing SIGAA login WebView')
        sigaa_credentials = smoke.index('Save synthetic SIGAA credentials')
        self.assertLess(sigaa_action, sigaa_webview)
        self.assertLess(sigaa_webview, sigaa_webview_closed)
        self.assertLess(sigaa_webview_closed, sigaa_credentials)
        self.assertIn('credentials=absent', smoke[sigaa_action:sigaa_webview_closed])
        self.assertIn(
            "stage=sigaa_webview_destroyed",
            smoke[sigaa_webview_closed:sigaa_credentials],
        )

    def test_android_smoke_rechecks_sigaa_save_button_after_keyboard_dismissal(self):
        smoke = (ROOT / ".github/scripts/makepad-android-smoke.sh").read_text(
            encoding="utf-8"
        )
        credential_entry = smoke.index("Save synthetic SIGAA credentials")
        keyboard_dismissal = smoke.index("adb_input keyevent KEYCODE_BACK", credential_entry)
        save_click = smoke.index('adb_input tap "$sigaa_save_x" "$sigaa_save_y"', keyboard_dismissal)
        preflight = smoke[keyboard_dismissal:save_click]
        self.assertIn("suap-makepad-profile-sigaa-after-keyboard.png", preflight)
        self.assertIn("--find-profile-sigaa-save-button", preflight)
        self.assertIn("refreshed_sigaa_controls", preflight)
        self.assertIn(
            "--find-profile-sigaa-save-button \"$sigaa_credentials_saved_screen\"",
            smoke[save_click:],
        )
        self.assertIn("--check-sigaa-credentials-saved", smoke[save_click:])


if __name__ == "__main__":
    unittest.main()

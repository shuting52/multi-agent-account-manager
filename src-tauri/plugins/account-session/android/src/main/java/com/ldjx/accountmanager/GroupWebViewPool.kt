package com.ldjx.accountmanager

import android.content.Context
import android.content.MutableContextWrapper
import android.os.Build
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.webkit.ProfileStore
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature

// 0.2.20：群聊多 WebView 并行池。
//
// 每个群聊成员一个后台 WebView，各绑自己账号的 Profile（Cookie / WebStorage
// 隔离），与前台单会话槽互不干扰；回合不再串行排队。
// 池子只活在进程内存里，不落盘；上限 5 个，超了按最近最少使用淘汰，
// 被淘汰成员的下一轮自动回落串行老路（Rust 侧 open 失败即回落）。
// 所有方法都必须在主线程调用（插件命令层已保证 runOnUiThread）。
object GroupWebViewPool {
    const val MAX_POOL_SIZE = 5

    private data class PoolEntry(
        var spec: AndroidAccountSessionSpec,
        val webView: WebView,
        var lastUsedMs: Long,
        var dead: Boolean = false,
    )

    private val lock = Any()
    // access-order：每次取用都把条目移到队尾，队首即最近最少使用。
    private val entries = LinkedHashMap<String, PoolEntry>(8, 0.75f, true)

    fun isSupported(): Boolean =
        runCatching { WebViewFeature.isFeatureSupported(WebViewFeature.MULTI_PROFILE) }
            .getOrDefault(false)

    // 打开（或复用）某成员的后台页。返回 null = 打不开（调用方回落串行），
    // true = 复用已有页，false = 新建页并开始加载入口地址。
    fun acquire(context: Context, spec: AndroidAccountSessionSpec): Boolean? {
        if (!isSupported()) return null
        synchronized(lock) {
            val now = System.currentTimeMillis()
            entries[spec.uuid]?.let { entry ->
                if (!entry.dead) {
                    entry.spec = spec
                    entry.lastUsedMs = now
                    return true
                }
                destroyLocked(entry)
                entries.remove(spec.uuid)
            }
            // Profile 必须已存在（账号已在应用里登录过）；不存在说明登录态丢了，
            // 不在这里新建空 Profile，回落串行让正常流程报错。
            if (!ProfileStore.getInstance().allProfileNames.contains(spec.uuid)) return null
            while (entries.size >= MAX_POOL_SIZE) {
                val eldest = entries.entries.firstOrNull() ?: break
                destroyLocked(eldest.value)
                entries.remove(eldest.key)
            }
            val wv = runCatching {
                WebView(MutableContextWrapper(context.applicationContext)).apply {
                    WebViewCompat.setProfile(this, spec.uuid)
                }
            }.getOrNull() ?: return null
            if (runCatching { WebViewCompat.getProfile(wv).name }.getOrNull() != spec.uuid) {
                runCatching { wv.destroy() }
                return null
            }
            val entry = PoolEntry(spec = spec, webView = wv, lastUsedMs = now)
            entries[spec.uuid] = entry
            configurePoolWebView(wv, entry)
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                wv.setRendererPriorityPolicy(WebView.RENDERER_PRIORITY_IMPORTANT, false)
            }
            wv.loadUrl(spec.entryUrl)
            return false
        }
    }

    // 在某成员的后台页上执行 JS。返回 false = 该成员没有可用的池子页。
    fun evaluate(uuid: String, script: String, callback: (String?) -> Unit): Boolean {
        val entry = synchronized(lock) { entries[uuid] } ?: return false
        if (entry.dead) return false
        entry.lastUsedMs = System.currentTimeMillis()
        return try {
            entry.webView.evaluateJavascript(script) { raw -> callback(raw) }
            true
        } catch (_: Throwable) {
            false
        }
    }

    private fun destroyLocked(entry: PoolEntry) {
        entry.dead = true
        runCatching { entry.webView.destroy() }
    }

    private fun markDeadAndDestroy(entry: PoolEntry) {
        synchronized(lock) {
            if (entries[entry.spec.uuid] === entry) entries.remove(entry.spec.uuid)
            destroyLocked(entry)
        }
    }

    private fun sanitizePoolUserAgent(raw: String): String {
        // 与 AccountWebActivity 同款：去掉 WebView 标识与 Version 段。
        return raw
            .replace("; wv)", ")")
            .replace(Regex("""Version/\d+(?:\.\d+)*\s+"""), "")
    }

    private fun configurePoolWebView(wv: WebView, entry: PoolEntry) {
        val spec = entry.spec
        wv.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            databaseEnabled = true
            setSupportMultipleWindows(false)
            javaScriptCanOpenWindowsAutomatically = false
            allowFileAccess = false
            allowContentAccess = false
            mediaPlaybackRequiresUserGesture = false
            mixedContentMode = WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE
            val cleanUa = sanitizePoolUserAgent(userAgentString)
            if (cleanUa != userAgentString) userAgentString = cleanUa
        }
        spec.timezoneInitScript?.takeIf { it.isNotBlank() }?.let { tzScript ->
            if (WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
                runCatching {
                    WebViewCompat.addDocumentStartJavaScript(wv, tzScript, setOf("*"))
                }
            }
        }
        wv.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(
                view: WebView,
                request: WebResourceRequest,
            ): Boolean {
                if (view !== entry.webView || entry.dead) return true
                val scheme = request.url?.scheme?.lowercase() ?: ""
                if (scheme !in setOf("http", "https", "about", "blob", "data")) return true
                if (!request.isForMainFrame) return false
                val uri = request.url
                if (AccountSessionCoordinator.isGoogleOAuthHost(uri)) return true
                return !AccountSessionCoordinator.hostMatchesAllowed(uri, entry.spec.allowedHosts)
            }

            override fun onPageFinished(view: WebView, url: String?) {
                if (view !== entry.webView || entry.dead) return
                // 池子页不挂在界面上，onPageCommitVisible 不触发，
                // onPageFinished 是唯一就绪信号（0.2.9 同款处理）。
                if (url != null && url != "about:blank") {
                    AccountSessionCoordinator.emitPoolPageLoadFinished(
                        entry.spec.providerId,
                        entry.spec.uuid,
                        entry.spec.switchSeq,
                        entry.spec.viewInstanceId,
                        url,
                    )
                }
            }

            override fun onReceivedError(
                view: WebView,
                request: WebResourceRequest,
                error: WebResourceError,
            ) {
                if (view === entry.webView && !entry.dead && request.isForMainFrame) {
                    AccountSessionCoordinator.emitPoolPageFailed(
                        entry.spec.providerId,
                        entry.spec.uuid,
                        entry.spec.switchSeq,
                        entry.spec.viewInstanceId,
                        "页面加载失败（${error.errorCode}）",
                    )
                }
            }

            override fun onReceivedHttpError(
                view: WebView,
                request: WebResourceRequest,
                errorResponse: WebResourceResponse,
            ) {
                if (view === entry.webView && !entry.dead && request.isForMainFrame &&
                    errorResponse.statusCode >= 400
                ) {
                    AccountSessionCoordinator.emitPoolPageFailed(
                        entry.spec.providerId,
                        entry.spec.uuid,
                        entry.spec.switchSeq,
                        entry.spec.viewInstanceId,
                        "页面返回 HTTP ${errorResponse.statusCode}",
                    )
                }
            }

            override fun onRenderProcessGone(
                view: WebView,
                detail: android.webkit.RenderProcessGoneDetail,
            ): Boolean {
                if (view === entry.webView) markDeadAndDestroy(entry)
                return true
            }
        }
    }
}

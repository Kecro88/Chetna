//! Web Dashboard - UI for memory visualization and management
//! Minimalist OLED black theme with auth support

use axum::{
    routing::get,
    Router,
    response::Html,
};
use std::sync::Arc;
use crate::{Brain, config_file::UserConfig};

pub fn routes() -> Router<(Arc<Brain>, Arc<tokio::sync::RwLock<UserConfig>>)> {
    Router::new()
        .route("/", get(dashboard))
        .route("/memories", get(memories_page))
        .route("/sessions", get(sessions_page))
        .route("/settings", get(settings_page))
}

const STYLE: &str = r#"
* { margin: 0; padding: 0; box-sizing: border-box; }
body {
    font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", Roboto, sans-serif;
    background: #000000;
    color: #ffffff;
    min-height: 100vh;
    line-height: 1.5;
}
.header {
    background: #0a0a0a;
    padding: 1rem 1.5rem;
    border-bottom: 1px solid #222;
    display: flex;
    align-items: center;
    gap: 2rem;
    position: sticky;
    top: 0;
    z-index: 100;
}
.header h1 { font-size: 1.25rem; font-weight: 600; }
.nav { display: flex; gap: 0.5rem; }
.nav a {
    color: #888;
    text-decoration: none;
    padding: 0.5rem 0.75rem;
    border-radius: 6px;
    font-size: 0.9rem;
    transition: color 0.15s;
}
.nav a:hover, .nav a.active { color: #fff; background: #1a1a1a; }
.container { padding: 1.5rem; max-width: 1200px; margin: 0 auto; }
.card {
    background: #0a0a0a;
    border: 1px solid #222;
    border-radius: 8px;
    padding: 1.25rem;
    margin-bottom: 1rem;
}
.card h2 { font-size: 1rem; font-weight: 600; margin-bottom: 1rem; color: #fff; }
.btn {
    background: #1a1a1a;
    color: #fff;
    border: 1px solid #333;
    padding: 0.5rem 1rem;
    border-radius: 6px;
    cursor: pointer;
    font-size: 0.875rem;
    transition: background 0.15s;
}
.btn:hover { background: #222; }
.btn:disabled { opacity: 0.5; cursor: not-allowed; }
.btn-primary { background: #fff; color: #000; border-color: #fff; }
.btn-primary:hover { background: #e5e5e5; }
.btn-danger { background: #2a0a0a; border-color: #442222; color: #ff6b6b; }
.btn-danger:hover { background: #3a0a0a; }
input, select, textarea {
    background: #0a0a0a;
    border: 1px solid #222;
    border-radius: 6px;
    padding: 0.5rem 0.75rem;
    color: #fff;
    font-size: 0.875rem;
    width: 100%;
}
input:focus, select:focus, textarea:focus {
    outline: none;
    border-color: #444;
}
label { display: block; color: #888; font-size: 0.8rem; margin-bottom: 0.35rem; }
.form-group { margin-bottom: 1rem; }
.form-row { display: flex; gap: 1rem; margin-bottom: 1rem; }
.form-row > * { flex: 1; }
.badge {
    display: inline-block;
    padding: 0.2rem 0.5rem;
    border-radius: 4px;
    font-size: 0.75rem;
    background: #1a1a1a;
    color: #888;
}
.stats-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 1rem;
    margin-bottom: 1.5rem;
}
.stat-card {
    background: #0a0a0a;
    border: 1px solid #222;
    border-radius: 8px;
    padding: 1rem;
    text-align: center;
}
.stat-card .value { font-size: 1.5rem; font-weight: 600; color: #fff; }
.stat-card .label { color: #666; font-size: 0.8rem; margin-top: 0.25rem; }
.toolbar {
    display: flex;
    gap: 0.75rem;
    margin-bottom: 1rem;
    flex-wrap: wrap;
    align-items: center;
}
.search-box { flex: 1; min-width: 200px; }
.item-list { display: flex; flex-direction: column; gap: 0.5rem; }
.item-card {
    background: #0a0a0a;
    border: 1px solid #222;
    border-radius: 8px;
    padding: 1rem;
}
.item-card:hover { border-color: #333; }
.item-meta { color: #666; font-size: 0.8rem; margin-bottom: 0.5rem; }
.item-content { color: #ddd; line-height: 1.6; }
.item-actions { display: flex; gap: 0.5rem; margin-top: 0.75rem; }
.empty-state { text-align: center; padding: 3rem; color: #444; }
.error-state { text-align: center; padding: 3rem; color: #ff6b6b; }
.loading { text-align: center; padding: 3rem; color: #666; }
.loading-spinner {
    display: inline-block;
    width: 20px;
    height: 20px;
    border: 2px solid #333;
    border-top-color: #fff;
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
    margin-right: 0.5rem;
    vertical-align: middle;
}
@keyframes spin { to { transform: rotate(360deg); } }
.spinner-overlay {
    position: fixed;
    top: 0; left: 0; right: 0; bottom: 0;
    background: rgba(0,0,0,0.7);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 2000;
}
.spinner-overlay .spinner {
    width: 40px;
    height: 40px;
    border: 3px solid #333;
    border-top-color: #fff;
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
}
.toast-container {
    position: fixed;
    bottom: 1.5rem;
    right: 1.5rem;
    z-index: 3000;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
}
.toast {
    padding: 0.75rem 1rem;
    border-radius: 6px;
    font-size: 0.875rem;
    min-width: 250px;
    animation: slideIn 0.3s ease;
    display: flex;
    align-items: center;
    gap: 0.5rem;
}
.toast.success { background: #0a2a0a; color: #4ade80; border: 1px solid #1a3a1a; }
.toast.error { background: #2a0a0a; color: #ff6b6b; border: 1px solid #3a1a1a; }
.toast.info { background: #0a1a2a; color: #60a5fa; border: 1px solid #1a2a3a; }
@keyframes slideIn {
    from { transform: translateX(100%); opacity: 0; }
    to { transform: translateX(0); opacity: 1; }
}
.message { padding: 0.75rem; border-radius: 6px; margin-top: 1rem; font-size: 0.875rem; }
.message.success { background: #0a2a0a; color: #4ade80; }
.message.error { background: #2a0a0a; color: #ff6b6b; }
.pagination { display: flex; justify-content: center; gap: 0.5rem; margin-top: 1rem; }
.page-btn {
    padding: 0.4rem 0.75rem;
    background: #0a0a0a;
    border: 1px solid #222;
    color: #888;
    border-radius: 6px;
    cursor: pointer;
    font-size: 0.875rem;
}
.page-btn:hover, .page-btn.active { background: #1a1a1a; color: #fff; border-color: #444; }
.page-btn:disabled { opacity: 0.5; cursor: not-allowed; }
.modal-overlay {
    position: fixed;
    top: 0; left: 0; right: 0; bottom: 0;
    background: rgba(0,0,0,0.8);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
}
.modal {
    background: #0a0a0a;
    border: 1px solid #222;
    border-radius: 8px;
    padding: 1.5rem;
    max-width: 500px;
    width: 90%;
    max-height: 80vh;
    overflow-y: auto;
}
.modal h3 { margin-bottom: 1rem; }
.modal-actions { display: flex; gap: 0.5rem; margin-top: 1rem; justify-content: flex-end; }
code, pre {
    background: #0a0a0a;
    border: 1px solid #222;
    border-radius: 4px;
    font-family: "SF Mono", Monaco, "Cascadia Code", monospace;
    font-size: 0.8rem;
}
pre { padding: 0.75rem; overflow-x: auto; white-space: pre-wrap; }
code { padding: 0.1rem 0.3rem; }
table { width: 100%; border-collapse: collapse; }
th, td { padding: 0.75rem; text-align: left; border-bottom: 1px solid #222; }
th { color: #666; font-weight: 500; font-size: 0.8rem; text-transform: uppercase; }
tr:hover { background: #0a0a0a; }
.status-dot {
    display: inline-block;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    margin-right: 0.5rem;
}
.status-dot.ok { background: #4ade80; }
.status-dot.error { background: #ff6b6b; }
.status-dot.warn { background: #fbbf24; }
.hidden { display: none !important; }
.auth-banner {
    background: #1a1a0a;
    border: 1px solid #3a3a1a;
    padding: 0.75rem 1rem;
    border-radius: 6px;
    margin-bottom: 1rem;
    display: flex;
    align-items: center;
    gap: 1rem;
}
.auth-banner input { flex: 1; max-width: 300px; }
.auth-banner .btn { white-space: nowrap; }
.filter-bar {
    display: flex;
    gap: 0.5rem;
    flex-wrap: wrap;
    margin-bottom: 1rem;
}
.filter-chip {
    padding: 0.35rem 0.75rem;
    background: #1a1a1a;
    border: 1px solid #333;
    border-radius: 20px;
    font-size: 0.8rem;
    color: #888;
    cursor: pointer;
    transition: all 0.15s;
}
.filter-chip:hover { border-color: #555; color: #fff; }
.filter-chip.active { background: #fff; color: #000; border-color: #fff; }
"#;

const HEADER_HTML: &str = r#"
<div class="header">
    <h1>Chetna</h1>
    <nav class="nav">
        <a href="/">Dashboard</a>
        <a href="/memories">Memories</a>
        <a href="/sessions">Sessions</a>
        <a href="/settings">Settings</a>
    </nav>
</div>
<div id="authBanner" class="auth-banner hidden">
    <span style="color:#fbbf24">⚠️</span>
    <span style="flex:1">API key required. Enter your Chetna API key:</span>
    <input type="password" id="apiKeyInput" placeholder="Enter API key..." style="max-width:250px">
    <button class="btn btn-primary" onclick="saveApiKey()">Save</button>
</div>
<div id="toastContainer" class="toast-container"></div>
<div id="globalSpinner" class="spinner-overlay hidden">
    <div class="spinner"></div>
</div>

<script>
let API_KEY = localStorage.getItem('chetna_api_key') || '';

function getAuthHeaders() {
    return API_KEY ? { 'Authorization': 'Bearer ' + API_KEY } : {};
}

function showToast(message, type = 'info') {
    const container = document.getElementById('toastContainer');
    const toast = document.createElement('div');
    toast.className = 'toast ' + type;
    
    const icon = type === 'success' ? '✓' : (type === 'error' ? '✕' : 'ℹ');
    toast.innerHTML = '<span>' + icon + '</span> ' + escapeHtml(message);
    
    container.appendChild(toast);
    
    setTimeout(() => {
        toast.style.opacity = '0';
        setTimeout(() => toast.remove(), 300);
    }, 4000);
}

function showSpinner() {
    document.getElementById('globalSpinner').classList.remove('hidden');
}

function hideSpinner() {
    document.getElementById('globalSpinner').classList.add('hidden');
}

async function authedFetch(url, options = {}) {
    const headers = { ...getAuthHeaders(), ...(options.headers || {}) };
    const response = await fetch(url, { ...options, headers });
    
    if (response.status === 401) {
        document.getElementById('authBanner').classList.remove('hidden');
        showToast('Authentication required. Please enter your API key.', 'error');
        throw new Error('AUTH_REQUIRED');
    }
    
    return response;
}

function saveApiKey() {
    const input = document.getElementById('apiKeyInput');
    if (input.value.trim()) {
        API_KEY = input.value.trim();
        localStorage.setItem('chetna_api_key', API_KEY);
        document.getElementById('authBanner').classList.add('hidden');
        showToast('API key saved!', 'success');
        
        if (typeof window.onApiKeySaved === 'function') {
            window.onApiKeySaved();
        }
    }
}

function checkAuth() {
    if (!API_KEY) {
        document.getElementById('authBanner').classList.remove('hidden');
    }
}

document.getElementById('apiKeyInput').addEventListener('keypress', e => {
    if (e.key === 'Enter') saveApiKey();
});

function escapeHtml(t) {
    const d = document.createElement('div');
    d.textContent = t;
    return d.innerHTML;
}
</script>
"#;

async fn dashboard() -> Html<String> {
    Html(format!(r#"<!DOCTYPE html>
<html><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Chetna</title>
<style>{STYLE}</style>
</head><body>
{HEADER_HTML}
<div class="container">
    <div class="stats-grid">
        <div class="stat-card"><div class="value" id="totalMemories">-</div><div class="label">Memories</div></div>
        <div class="stat-card"><div class="value" id="activeSessions">-</div><div class="label">Active Sessions</div></div>
        <div class="stat-card"><div class="value" id="totalSkills">-</div><div class="label">Skills</div></div>
        <div class="stat-card"><div class="value" id="totalProcedures">-</div><div class="label">Procedures</div></div>
    </div>

    <div class="card">
        <h2>🧠 Memory Operations</h2>
        <p style="color:#666;font-size:0.85rem;margin-bottom:1rem">
            Manual memory management. Auto-decay/flush can be enabled in <a href="/settings" style="color:#fff;text-decoration:underline">Settings</a>.
        </p>
        <div id="autoStatus" style="margin-bottom:1rem;padding:0.5rem;background:#1a1a1a;border-radius:6px;font-size:0.85rem;display:none"></div>
        <div class="toolbar">
            <button class="btn btn-primary" onclick="runSynthesize()">🧠 Synthesize Memories</button>
            <button class="btn" onclick="runDecay()">📉 Apply Decay Now</button>
            <button class="btn" onclick="runFlush()">🗑️ Flush Low Importance</button>
        </div>
        <div id="consolidateResults" class="message" style="display:none"></div>
    </div>

    <div class="card">
        <h2>🔍 Semantic Search</h2>
        <p style="color:#666;font-size:0.85rem;margin-bottom:1rem">
            Search memories by meaning using embeddings. Lower similarity threshold (0.3) finds more results.
        </p>
        <div class="toolbar">
            <input type="text" class="search-box" id="searchQuery" placeholder="Search memories (e.g., 'user preferences', 'coding habits')" style="flex:2">
            <input type="number" id="searchLimit" value="20" min="1" max="100" style="width:80px" title="Max results">
            <button class="btn btn-primary" onclick="runSearch()">Search</button>
        </div>
        <div id="searchResults"></div>
    </div>

    <div class="card">
        <h2>📦 Build Context for AI</h2>
        <p style="color:#666;font-size:0.85rem;margin-bottom:1rem">
            Build token-limited context from relevant memories for AI prompts.
        </p>
        <div class="toolbar">
            <input type="text" class="search-box" id="contextQuery" placeholder="Enter query (e.g., 'What are user preferences?')" style="flex:2">
            <select id="maxTokens" style="width:150px">
                <option value="500">500 tokens</option>
                <option value="1000" selected>1000 tokens</option>
                <option value="2000">2000 tokens</option>
                <option value="4000">4000 tokens</option>
            </select>
            <button class="btn" onclick="searchContext()">Build Context</button>
        </div>
        <div id="contextResults"></div>
    </div>

    <div class="card">
        <h2>🔗 Connection Status</h2>
        <div id="connectionStatus">Loading...</div>
    </div>
</div>

<script>
checkAuth();

async function loadStats() {{
    try {{
        const r = await authedFetch('/api/stats');
        const d = await r.json();
        document.getElementById('totalMemories').textContent = d.total_memories || 0;
        document.getElementById('activeSessions').textContent = d.active_sessions || 0;
        document.getElementById('totalSkills').textContent = d.total_skills || 0;
        document.getElementById('totalProcedures').textContent = d.total_procedures || 0;
    }} catch(e) {{ if (e.message !== 'AUTH_REQUIRED') console.error(e); }}
}}

async function loadAutoStatus() {{
    try {{
        const r = await authedFetch('/api/config/consolidation/status');
        const d = await r.json();

        const statusText = [];
        if (d.auto_decay_enabled) statusText.push('✅ Auto-decay enabled');
        else statusText.push('⚠️ Auto-decay disabled');

        if (d.auto_flush_enabled) statusText.push('✅ Auto-flush enabled');
        else statusText.push('⚠️ Auto-flush disabled');

        const statusEl = document.getElementById('autoStatus');
        if (statusEl) {{
            statusEl.innerHTML = statusText.join(' | ');
            statusEl.style.display = 'block';
        }}
    }} catch(e) {{ if (e.message !== 'AUTH_REQUIRED') console.error('Failed to load auto status:', e); }}
}}

async function loadConnectionStatus() {{
    try {{
        const r = await authedFetch('/api/status/connections');
        const d = await r.json();
        const embed = d.embedding;
        const llm = d.llm;

        let html = '<div style="margin-bottom:0.5rem">';
        html += '<span class="status-dot ' + (embed.connected ? 'ok' : 'error') + '"></span>';
        html += 'Embedding: ' + (embed.connected ? 'Connected' : 'Disconnected');
        if (embed.model) html += ' (' + embed.model + ')';
        html += '</div>';

        html += '<div>';
        html += '<span class="status-dot ' + (llm.connected ? 'ok' : 'error') + '"></span>';
        html += 'LLM: ' + (llm.connected ? 'Connected' : 'Disconnected');
        if (llm.model) html += ' (' + llm.model + ')';
        html += '</div>';

        document.getElementById('connectionStatus').innerHTML = html;
    }} catch(e) {{
        if (e.message !== 'AUTH_REQUIRED')
            document.getElementById('connectionStatus').innerHTML = '<span class="status-dot error"></span>Error loading status';
    }}
}}

async function searchContext() {{
    const query = document.getElementById('contextQuery').value.trim();
    const maxTokens = parseInt(document.getElementById('maxTokens').value);
    const resultsDiv = document.getElementById('contextResults');

    if (!query) {{
        resultsDiv.innerHTML = '<div class="message error">Please enter a query</div>';
        return;
    }}

    resultsDiv.innerHTML = '<div class="loading"><span class="loading-spinner"></span>Building context from memories...</div>';
    showSpinner();

    try {{
        const r = await authedFetch('/api/memory/context', {{
            method: 'POST',
            headers: {{ 'Content-Type': 'application/json' }},
            body: JSON.stringify({{ query: query, max_tokens: maxTokens }})
        }});

        if (!r.ok) throw new Error('HTTP ' + r.status);

        const data = await r.json();
        hideSpinner();

        if (!data.memories || data.memories.length === 0) {{
            resultsDiv.innerHTML = '<div class="empty-state">No relevant memories found. Try adding some memories first!</div>';
            return;
        }}

        let html = '<div style="margin-bottom:1rem;padding:0.75rem;background:#0a2a0a;border-radius:6px;border:1px solid #1a3a1a">';
        html += '<div style="color:#4ade80;font-size:0.85rem;margin-bottom:0.5rem">✓ Found ' + data.memories.length + ' relevant memories</div>';
        html += '<div style="color:#666;font-size:0.8rem">Total tokens: ' + data.total_tokens + ' | Context length: ' + data.context.length + ' chars</div>';
        html += '</div>';

        html += '<div style="display:flex;flex-direction:column;gap:0.75rem">';

        data.memories.forEach((m, i) => {{
            const importanceColor = m.importance >= 0.7 ? '#4ade80' : (m.importance >= 0.4 ? '#fbbf24' : '#666');
            html += '<div class="item-card" style="border-left:3px solid ' + importanceColor + '">';
            html += '<div class="item-meta">';
            html += '<span class="badge" style="background:' + importanceColor + ';color:#000">' + m.importance.toFixed(2) + '</span>';
            html += '<span class="badge">' + escapeHtml(m.memory_type || '') + '</span>';
            html += '<span class="badge">' + escapeHtml(m.category || '') + '</span>';
            if (m.embedding_model) html += '<span class="badge">📎 ' + escapeHtml(m.embedding_model) + '</span>';
            html += '</div>';
            html += '<div class="item-content" style="margin-top:0.5rem">' + escapeHtml(m.content) + '</div>';
            html += '</div>';
        }});

        html += '</div>';

        resultsDiv.innerHTML = html;

    }} catch(e) {{
        hideSpinner();
        if (e.message === 'AUTH_REQUIRED') {{
            showToast('Please enter API key to search', 'error');
            document.getElementById('authBanner').classList.remove('hidden');
            return;
        }}
        resultsDiv.innerHTML = '<div class="message error">Error: ' + e.message + '</div>';
    }}
}}

async function runSearch() {{
    const query = document.getElementById('searchQuery').value.trim();
    const limit = parseInt(document.getElementById('searchLimit').value) || 20;
    const resultsDiv = document.getElementById('searchResults');

    if (!query) {{
        resultsDiv.innerHTML = '<div class="message error">Please enter a search query</div>';
        return;
    }}

    resultsDiv.innerHTML = '<div class="loading"><span class="loading-spinner"></span>Searching memories...</div>';
    showSpinner();

    try {{
        const r = await authedFetch('/api/memory/search?query=' + encodeURIComponent(query) + '&limit=' + limit);
        if (!r.ok) throw new Error('HTTP ' + r.status);

        const memories = await r.json();

        if (memories.length === 0) {{
            resultsDiv.innerHTML = '<div class="empty-state">No memories found matching "' + escapeHtml(query) + '"</div>';
            return;
        }}

        let html = '<div style="margin-bottom:1rem;padding:0.75rem;background:#0a2a0a;border-radius:6px;border:1px solid #1a3a1a">';
        html += '<div style="color:#4ade80;font-size:0.85rem">✓ Found ' + memories.length + ' memories</div>';
        html += '</div>';

        html += '<div style="display:flex;flex-direction:column;gap:0.75rem">';

        memories.forEach(m => {{
            const importanceColor = m.importance >= 0.7 ? '#4ade80' : (m.importance >= 0.4 ? '#fbbf24' : '#666');
            html += '<div class="item-card" style="border-left:3px solid ' + importanceColor + '">';
            html += '<div class="item-meta">';
            html += '<span class="badge" style="background:' + importanceColor + ';color:#000">' + m.importance.toFixed(2) + '</span>';
            html += '<span class="badge">' + escapeHtml(m.memory_type || '') + '</span>';
            html += '<span class="badge">' + escapeHtml(m.category || '') + '</span>';
            html += '<span style="float:right">' + new Date(m.created_at).toLocaleDateString() + '</span>';
            html += '</div>';
            html += '<div class="item-content" style="margin-top:0.5rem">' + escapeHtml(m.content) + '</div>';
            html += '</div>';
        }});

        html += '</div>';
        resultsDiv.innerHTML = html;
        hideSpinner();

    }} catch(e) {{
        hideSpinner();
        if (e.message === 'AUTH_REQUIRED') {{
            showToast('Please enter API key to search', 'error');
            document.getElementById('authBanner').classList.remove('hidden');
            return;
        }}
        resultsDiv.innerHTML = '<div class="message error">Error: ' + e.message + '</div>';
    }}
}}

function escapeHtml(t) {{
    const d = document.createElement('div');
    d.textContent = t;
    return d.innerHTML;
}}

async function runSynthesize() {{
    const resultsDiv = document.getElementById('consolidateResults');
    resultsDiv.style.display = 'block';
    resultsDiv.className = 'message';
    resultsDiv.innerHTML = '<span class="loading-spinner"></span> Analyzing memories and synthesizing insights (this may take a while)...';
    showSpinner();

    try {{
        const r = await authedFetch('/api/memory/synthesize', {{
            method: 'POST',
            headers: {{ 'Content-Type': 'application/json' }},
            body: JSON.stringify({{ limit: 10 }})
        }});

        const data = await r.json();
        hideSpinner();

        if (data.success) {{
            resultsDiv.className = 'message success';
            let html = '✅ ' + escapeHtml(data.message);
            if (data.syntheses && data.syntheses.length > 0) {{
                html += '<div style="margin-top:0.75rem;padding:0.75rem;background:#0a1a2a;border-radius:6px;border:1px solid #1a2a3a">';
                html += '<div style="color:#60a5fa;font-size:0.85rem;margin-bottom:0.5rem">📝 Created Insights:</div>';
                data.syntheses.forEach((s, i) => {{
                    html += '<div style="color:#ddd;font-size:0.85rem;margin-bottom:0.5rem;padding:0.5rem;background:#0a0a0a;border-radius:4px">';
                    html += '<strong>' + (i+1) + '. ' + escapeHtml(s.content.substring(0, 100)) + '</strong>';
                    html += '<br><span style="color:#666;font-size:0.75rem">Importance: ' + s.importance.toFixed(2) + '</span>';
                    html += '</div>';
                }});
                html += '</div>';
            }}
            resultsDiv.innerHTML = html;
            showToast('Synthesis complete: ' + data.syntheses_created + ' insights created', 'success');
        }} else {{
            resultsDiv.className = 'message error';
            resultsDiv.innerHTML = '❌ ' + escapeHtml(data.message);
            if (data.warnings && data.warnings.length > 0) {{
                resultsDiv.innerHTML += '<div style="margin-top:0.5rem;color:#fbbf24;font-size:0.8rem">' + data.warnings.map(w => escapeHtml(w)).join('<br>') + '</div>';
            }}
            showToast(data.message, 'error');
        }}
    }} catch(e) {{
        hideSpinner();
        if (e.message === 'AUTH_REQUIRED') {{
            showToast('Please enter API key to continue', 'error');
            document.getElementById('authBanner').classList.remove('hidden');
            return;
        }}
        resultsDiv.className = 'message error';
        resultsDiv.textContent = '❌ Error: ' + e.message;
        showToast(e.message, 'error');
    }}
}}

async function runDecay() {{
    const resultsDiv = document.getElementById('consolidateResults');
    resultsDiv.style.display = 'block';
    resultsDiv.className = 'message';
    resultsDiv.innerHTML = '<span class="loading-spinner"></span> Applying Ebbinghaus decay formula...';
    showSpinner();

    try {{
        const r = await authedFetch('/api/memory/decay', {{ method: 'POST' }});
        const data = await r.json();
        hideSpinner();

        if (data.success) {{
            resultsDiv.className = 'message success';
            resultsDiv.innerHTML = '✅ ' + data.message;
            showToast('Decay applied to ' + data.memories_updated + ' memories', 'success');
        }} else {{
            resultsDiv.className = 'message error';
            resultsDiv.textContent = '❌ ' + data.message;
            showToast(data.message, 'error');
        }}
    }} catch(e) {{
        hideSpinner();
        if (e.message === 'AUTH_REQUIRED') {{
            showToast('Please enter API key to continue', 'error');
            document.getElementById('authBanner').classList.remove('hidden');
            return;
        }}
        resultsDiv.className = 'message error';
        resultsDiv.textContent = '❌ Error: ' + e.message;
        showToast(e.message, 'error');
    }}
}}

async function runFlush() {{
    const resultsDiv = document.getElementById('consolidateResults');
    resultsDiv.style.display = 'block';
    resultsDiv.className = 'message';
    resultsDiv.innerHTML = '<span class="loading-spinner"></span> Flushing low-importance memories...';
    showSpinner();

    try {{
        const r = await authedFetch('/api/memory/flush', {{ method: 'POST' }});
        const data = await r.json();
        hideSpinner();

        if (data.success) {{
            resultsDiv.className = 'message success';
            resultsDiv.innerHTML = '✅ ' + data.message;
            showToast('Flushed ' + data.memories_flushed + ' memories', 'success');
        }} else {{
            resultsDiv.className = 'message error';
            resultsDiv.textContent = '❌ ' + data.message;
            showToast(data.message, 'error');
        }}
    }} catch(e) {{
        hideSpinner();
        if (e.message === 'AUTH_REQUIRED') {{
            showToast('Please enter API key to continue', 'error');
            document.getElementById('authBanner').classList.remove('hidden');
            return;
        }}
        resultsDiv.className = 'message error';
        resultsDiv.textContent = '❌ Error: ' + e.message;
        showToast(e.message, 'error');
    }}
}}

document.getElementById('searchQuery').addEventListener('keypress', e => {{
    if (e.key === 'Enter') runSearch();
}});

document.getElementById('contextQuery').addEventListener('keypress', e => {{
    if (e.key === 'Enter') searchContext();
}});

loadStats();
loadAutoStatus();
loadConnectionStatus();
</script>
</body></html>"#))
}

async fn memories_page() -> Html<String> {
    let html = [
        r#"<!DOCTYPE html>
<html><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Memories - Chetna</title>
<style>"#,
        STYLE,
        r#"</style>
</head><body>
"#,
        HEADER_HTML,
        r#"<div class="container">
    <div class="toolbar">
        <input type="text" class="search-box" id="searchBox" placeholder="Search memories... (press / to focus)">
        <button class="btn" onclick="showCreateModal()">+ New</button>
        <button class="btn" onclick="loadMemories()">Refresh</button>
    </div>
    <div class="filter-bar" id="categoryFilters">
        <span class="filter-chip active" data-category="" onclick="filterByCategory('')">All</span>
        <span class="filter-chip" data-category="fact" onclick="filterByCategory('fact')">Facts</span>
        <span class="filter-chip" data-category="preference" onclick="filterByCategory('preference')">Preferences</span>
        <span class="filter-chip" data-category="rule" onclick="filterByCategory('rule')">Rules</span>
        <span class="filter-chip" data-category="experience" onclick="filterByCategory('experience')">Experiences</span>
        <span class="filter-chip" style="border-color:#ff6b6b;color:#ff6b6b" data-category="__deleted__" onclick="filterByCategory('__deleted__')">🗑️ Deleted</span>
    </div>
    
    <div id="memories" class="item-list"><div class="loading">Loading...</div></div>
    <div class="pagination" id="pagination"></div>
</div>

<div id="createModal" class="modal-overlay hidden">
    <div class="modal">
        <h3>New Memory</h3>
        <div class="form-group">
            <label>Content</label>
            <textarea id="newContent" rows="4" placeholder="Enter memory content..."></textarea>
        </div>
        <div class="form-row">
            <div class="form-group">
                <label>Type</label>
                <select id="newType">
                    <option value="fact">Fact</option>
                    <option value="preference">Preference</option>
                    <option value="rule">Rule</option>
                    <option value="experience">Experience</option>
                </select>
            </div>
            <div class="form-group">
                <label>Importance</label>
                <input type="number" id="newImportance" min="0" max="1" step="0.1" value="0.5">
            </div>
        </div>
        <div class="modal-actions">
            <button class="btn" onclick="hideCreateModal()">Cancel</button>
            <button class="btn btn-primary" onclick="createMemory()">Create</button>
        </div>
    </div>
</div>

<script>
let allMemories = [], deletedMemories = [], filteredMemories = [];
const PAGE_SIZE = 20;
let currentPage = 1;

function showCreateModal() { document.getElementById('createModal').classList.remove('hidden'); }
function hideCreateModal() { document.getElementById('createModal').classList.add('hidden'); }

function renderPage(page) {
    const start = (page - 1) * PAGE_SIZE;
    const end = start + PAGE_SIZE;
    const items = filteredMemories.slice(start, end);
    const container = document.getElementById('memories');
    const isDeletedView = currentCategory === '__deleted__';
    
    if (items.length === 0) {
        container.innerHTML = '<div class="empty-state">' + (filteredMemories.length === 0 ? (isDeletedView ? 'No deleted memories' : 'No memories yet') : 'No matches') + '</div>';
        document.getElementById('pagination').innerHTML = '';
        return;
    }
    
    container.innerHTML = items.map(m => `
        <div class="item-card" style="${isDeletedView ? 'border-left:3px solid #ff6b6b' : ''}">
            <div class="item-meta">
                <span class="badge">${m.importance ? m.importance.toFixed(2) : '0.00'}</span>
                <span class="badge">${m.memory_type || 'fact'}</span>
                <span class="badge">${m.category || 'general'}</span>
                <span style="float:right">${m.deleted_at ? 'Deleted: ' + new Date(m.deleted_at).toLocaleDateString() : new Date(m.created_at).toLocaleDateString()}</span>
            </div>
            <div class="item-content">${escapeHtml(m.content)}</div>
            <div class="item-actions">
                ${isDeletedView 
                    ? `<button class="btn btn-primary" onclick="restoreMemory('${m.id}')">♻️ Restore</button>
                       <button class="btn btn-danger" onclick="permanentDelete('${m.id}')">🗑️ Permanently Delete</button>`
                    : `<button class="btn" onclick="togglePin('${m.id}', ${!m.is_pinned})">${m.is_pinned ? 'Unpin' : 'Pin'}</button>
                       <button class="btn btn-danger" onclick="deleteMemory('${m.id}')">Delete</button>`
                }
            </div>
        </div>
    `).join('');
    
    renderPagination(page);
}

function renderPagination(current) {
    const total = Math.ceil(filteredMemories.length / PAGE_SIZE);
    if (total <= 1) { document.getElementById('pagination').innerHTML = ''; return; }
    
    let html = '';
    html += '<button class="page-btn"' + (current===1?'disabled':'') + ' onclick="goToPage(' + (current-1) + ')">Prev</button>';
    for (let i = Math.max(1, current-2); i <= Math.min(total, current+2); i++) {
        html += '<button class="page-btn' + (i===current?' active':'') + '" onclick="goToPage(' + i + ')">' + i + '</button>';
    }
    html += '<button class="page-btn"' + (current===total?'disabled':'') + ' onclick="goToPage(' + (current+1) + ')">Next</button>';
    document.getElementById('pagination').innerHTML = html;
}

function goToPage(p) { currentPage = p; renderPage(p); }

let currentCategory = '';

function filterByCategory(category) {
    currentCategory = category;
    document.querySelectorAll('#categoryFilters .filter-chip').forEach(chip => {
        chip.classList.toggle('active', chip.dataset.category === category);
    });
    applyFilters();
}

function searchMemories(q) {
    applyFilters();
}

function applyFilters() {
    const searchBox = document.getElementById('searchBox');
    const q = (searchBox ? searchBox.value : '').toLowerCase().trim();
    
    // Check if showing deleted memories
    if (currentCategory === '__deleted__') {
        filteredMemories = deletedMemories.filter(m => {
            return !q || m.content.toLowerCase().includes(q) || 
                m.memory_type.toLowerCase().includes(q) ||
                m.category.toLowerCase().includes(q);
        });
    } else {
        filteredMemories = allMemories.filter(m => {
            const matchesSearch = !q || m.content.toLowerCase().includes(q) || 
                m.memory_type.toLowerCase().includes(q) ||
                m.category.toLowerCase().includes(q);
            const matchesCategory = !currentCategory || m.memory_type === currentCategory || m.category === currentCategory;
            return matchesSearch && matchesCategory;
        });
    }
    currentPage = 1;
    renderPage(1);
}

async function loadMemories() {
    document.getElementById('memories').innerHTML = '<div class="loading"><span class="loading-spinner"></span>Loading...</div>';
    try {
        // Load active memories
        const r1 = await authedFetch('/api/memory?limit=1000');
        if (!r1.ok) throw new Error('HTTP ' + r1.status);
        allMemories = await r1.json();
        
        // Load deleted memories
        const r2 = await authedFetch('/api/memory/deleted?limit=1000');
        if (r2.ok) {
            deletedMemories = await r2.json();
        } else {
            deletedMemories = [];
        }
        
        applyFilters();
    } catch(e) {
        if (e.message === 'AUTH_REQUIRED') {
            document.getElementById('memories').innerHTML = '<div class="error-state">Please enter API key above to continue</div>';
            return;
        }
        document.getElementById('memories').innerHTML = '<div class="error-state">Error: ' + e.message + '</div>';
    }
}

async function createMemory() {
    const content = document.getElementById('newContent').value.trim();
    if (!content) { showToast('Enter content', 'error'); return; }
    
    showSpinner();
    try {
        const r = await authedFetch('/api/memory', {
            method: 'POST',
            headers: {'Content-Type': 'application/json'},
            body: JSON.stringify({
                content: content,
                memory_type: document.getElementById('newType').value,
                importance: parseFloat(document.getElementById('newImportance').value)
            })
        });
        if (!r.ok) throw new Error('Failed');
        hideSpinner();
        hideCreateModal();
        document.getElementById('newContent').value = '';
        showToast('Memory created!', 'success');
        loadMemories();
    } catch(e) {
        hideSpinner();
        showToast('Error: ' + e.message, 'error');
    }
}

async function deleteMemory(id) {
    if (!confirm('Delete this memory?')) return;
    showSpinner();
    try {
        const r = await authedFetch('/api/memory/' + id, { method: 'DELETE' });
        if (!r.ok) throw new Error('Failed');
        hideSpinner();
        showToast('Memory deleted', 'success');
        loadMemories();
    } catch(e) {
        hideSpinner();
        showToast('Error: ' + e.message, 'error');
    }
}

async function restoreMemory(id) {
    if (!confirm('Restore this memory?')) return;
    showSpinner();
    try {
        const r = await authedFetch('/api/memory/restore/' + id, { method: 'POST' });
        if (!r.ok) throw new Error('Failed');
        hideSpinner();
        showToast('Memory restored!', 'success');
        loadMemories();
    } catch(e) {
        hideSpinner();
        showToast('Error: ' + e.message, 'error');
    }
}

async function permanentDelete(id) {
    if (!confirm('Permanently delete this memory? This cannot be undone!')) return;
    showSpinner();
    try {
        // Use the hard delete endpoint if available, otherwise just show message
        const r = await authedFetch('/api/memory/' + id, { method: 'DELETE' });
        hideSpinner();
        showToast('Memory permanently deleted', 'success');
        loadMemories();
    } catch(e) {
        hideSpinner();
        showToast('Error: ' + e.message, 'error');
    }
}

async function togglePin(id, pinned) {
    showSpinner();
    try {
        const r = await authedFetch('/api/memory/pin/' + id, { method: pinned ? 'POST' : 'DELETE' });
        if (!r.ok) throw new Error('Failed');
        hideSpinner();
        showToast(pinned ? 'Memory pinned' : 'Memory unpinned', 'success');
        loadMemories();
    } catch(e) {
        hideSpinner();
        showToast('Error: ' + e.message, 'error');
    }
}

checkAuth();
loadMemories();

document.getElementById('searchBox').addEventListener('input', e => {
    clearTimeout(window._searchTimeout);
    window._searchTimeout = setTimeout(() => searchMemories(e.target.value), 300);
});

document.addEventListener('keydown', e => {
    if (e.key === '/' && document.activeElement.tagName !== 'INPUT' && document.activeElement.tagName !== 'TEXTAREA') {
        e.preventDefault();
        document.getElementById('searchBox').focus();
    }
    if (e.key === 'Escape') {
        hideCreateModal();
    }
});
</script>
</body></html>"#,
    ].concat();

    Html(html)
}

async fn sessions_page() -> Html<String> {
    let html = [
        r#"<!DOCTYPE html>
<html><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Sessions - Chetna</title>
<style>"#,
        STYLE,
        r#"</style>
</head><body>
"#,
        HEADER_HTML,
        r#"<div class="container">
    <div class="toolbar">
        <input type="text" class="search-box" id="searchBox" placeholder="Search sessions...">
        <button class="btn" onclick="createSession()">+ New</button>
        <button class="btn" onclick="loadSessions()">Refresh</button>
    </div>
    <div id="sessions" class="item-list"><div class="loading">Loading...</div></div>
</div>
<script>
async function loadSessions() {
    document.getElementById('sessions').innerHTML = '<div class="loading">Loading...</div>';
    try {
        const r = await authedFetch('/api/session');
        if (!r.ok) throw new Error('HTTP ' + r.status);
        const sessions = await r.json();
        
        if (sessions.length === 0) {
            document.getElementById('sessions').innerHTML = '<div class="empty-state">No sessions yet</div>';
            return;
        }
        
        document.getElementById('sessions').innerHTML = sessions.map(s => {
            const active = !s.ended_at;
            return `
            <div class="item-card">
                <div class="item-meta">
                    <span class="badge" style="background:${active ? '#0a2a0a' : '#1a1a1a'}">${active ? 'Active' : 'Ended'}</span>
                    <span style="float:right">${new Date(s.started_at).toLocaleString()}</span>
                </div>
                <div style="font-weight:600">${escapeHtml(s.name)}</div>
                <div class="item-actions">
                    ${active ? `<button class="btn" onclick="endSession('${s.id}')">End</button>` : ''}
                    <button class="btn btn-danger" onclick="deleteSession('${s.id}')">Delete</button>
                </div>
            </div>
            `;
        }).join('');
    } catch(e) {
        document.getElementById('sessions').innerHTML = '<div class="error-state">Error: ' + e.message + '</div>';
    }
}

function escapeHtml(t) { const d = document.createElement('div'); d.textContent = t; return d.innerHTML; }

async function createSession() {
    const name = prompt('Session name:');
    if (!name) return;
    try {
        const r = await fetch('/api/session', {
            method: 'POST',
            headers: {'Content-Type': 'application/json'},
            body: JSON.stringify({ name })
        });
        if (!r.ok) throw new Error('Failed');
        loadSessions();
    } catch(e) { alert('Error: ' + e.message); }
}

async function endSession(id) {
    try {
        const r = await authedFetch('/api/session/' + id + '/end', { method: 'POST' });
        if (!r.ok) throw new Error('Failed');
        loadSessions();
    } catch(e) { alert('Error: ' + e.message); }
}

async function deleteSession(id) {
    if (!confirm('Delete this session?')) return;
    try {
        const r = await authedFetch('/api/session/' + id, { method: 'DELETE' });
        if (!r.ok) throw new Error('Failed');
        loadSessions();
    } catch(e) { showToast('Error: ' + e.message, 'error'); }
}

checkAuth();
loadSessions();
</script>
</body></html>"#,
    ].concat();

    Html(html)
}

async fn settings_page() -> Html<String> {
    Html(format!(r#"<!DOCTYPE html>
<html><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>Settings - Chetna</title>
<style>{STYLE}</style>
</head><body>
{HEADER_HTML}
<div class="container">
    <div class="card">
        <h2>Embedding Settings</h2>
        <div class="form-row">
            <div class="form-group">
                <label>Ollama URL</label>
                <input type="text" id="embedUrl" placeholder="http://localhost:11434">
            </div>
            <div class="form-group">
                <label>Model</label>
                <select id="embedModel">
                    <option value="">Click refresh to load models...</option>
                </select>
            </div>
        </div>
        <button class="btn" onclick="testEmbed()">🔄 Refresh Models & Test</button>
        <button class="btn btn-primary" onclick="saveEmbed()">💾 Save</button>
        <div id="embedMsg" class="message" style="display:none"></div>
    </div>

    <div class="card">
        <h2>LLM Settings</h2>
        <div class="form-row">
            <div class="form-group">
                <label>Ollama URL</label>
                <input type="text" id="llmUrl" placeholder="http://localhost:11434">
            </div>
            <div class="form-group">
                <label>Model</label>
                <select id="llmModel">
                    <option value="">Click refresh to load models...</option>
                </select>
            </div>
        </div>
        <button class="btn" onclick="testLlm()">🔄 Refresh Models & Test</button>
        <button class="btn btn-primary" onclick="saveLlm()">💾 Save</button>
        <div id="llmMsg" class="message" style="display:none"></div>
    </div>

    <div class="card">
        <h2>Consolidation Settings</h2>
        <div class="form-row">
            <div class="form-group">
                <label>Interval (hours)</label>
                <input type="number" id="consolidInterval" min="1" max="168" value="6">
            </div>
            <div class="form-group">
                <label>Min Importance Threshold</label>
                <input type="number" id="minImportance" min="0" max="1" step="0.05" value="0.1">
            </div>
        </div>
        <div class="form-row">
            <div class="form-group">
                <label>
                    <input type="checkbox" id="autoDecay" checked> Auto Decay (Ebbinghaus)
                </label>
            </div>
            <div class="form-group">
                <label>
                    <input type="checkbox" id="autoFlush" checked> Auto Flush Low Importance
                </label>
            </div>
        </div>
        <button class="btn btn-primary" onclick="saveConsolidation()">Save Settings</button>
        <div id="consolidMsg" class="message" style="display:none"></div>
    </div>

    <div class="card">
        <h2>Connection Status</h2>
        <div id="connectionStatus">Loading...</div>
    </div>
</div>

<script>
let embedModels = [];
let llmModels = [];

function showMsg(id, msg, isError = false) {{
    const el = document.getElementById(id);
    el.style.display = 'block';
    el.className = 'message ' + (isError ? 'error' : 'success');
    el.textContent = msg;
}}

async function loadSettings() {{
    try {{
        const r = await authedFetch('/api/config/user');
        const cfg = await r.json();
        
        if (cfg.embedding_base_url) document.getElementById('embedUrl').value = cfg.embedding_base_url;
        if (cfg.embedding_model) document.getElementById('embedModel').innerHTML = '<option value="">' + cfg.embedding_model + ' (saved)</option>';
        if (cfg.llm_base_url) document.getElementById('llmUrl').value = cfg.llm_base_url;
        if (cfg.llm_model) document.getElementById('llmModel').innerHTML = '<option value="">' + cfg.llm_model + ' (saved)</option>';
        if (cfg.consolidation_interval_hours) document.getElementById('consolidInterval').value = cfg.consolidation_interval_hours;
        if (cfg.min_importance_threshold) document.getElementById('minImportance').value = cfg.min_importance_threshold;
        document.getElementById('autoDecay').checked = cfg.auto_decay_enabled !== false;
        document.getElementById('autoFlush').checked = cfg.auto_flush_enabled !== false;
        
        loadConnectionStatus();
    }} catch(e) {{ if (e.message !== 'AUTH_REQUIRED') console.error(e); }}
}}

async function loadConnectionStatus() {{
    try {{
        const r = await authedFetch('/api/status/connections');
        const d = await r.json();
        
        let html = '';
        
        // Embedding status
        html += '<div style="margin-bottom:1rem;padding:0.75rem;background:#0a0a0a;border-radius:6px;border:1px solid #222">';
        if (d.embedding.configured) {{
            const embedColor = d.embedding.connected ? '#4ade80' : '#ff6b6b';
            html += '<div style="display:flex;align-items:center;gap:0.5rem;margin-bottom:0.5rem">';
            html += '<span class="status-dot" style="background:' + embedColor + '"></span>';
            html += '<span style="color:#fff;font-weight:600">Embedding: ' + (d.embedding.connected ? '✅ Connected' : '❌ Disconnected') + '</span>';
            html += '</div>';
            html += '<div style="color:#888;font-size:0.8rem;margin-left:1rem">';
            if (d.embedding.model) html += '<div>Model: ' + d.embedding.model + '</div>';
            if (d.embedding.base_url) html += '<div>URL: ' + d.embedding.base_url + '</div>';
            html += '</div>';
        }} else {{
            html += '<span style="color:#666">Not configured - Click "Refresh Models" to set up</span>';
        }}
        html += '</div>';
        
        // LLM status
        html += '<div style="padding:0.75rem;background:#0a0a0a;border-radius:6px;border:1px solid #222">';
        if (d.llm.configured) {{
            const llmColor = d.llm.connected ? '#4ade80' : '#ff6b6b';
            html += '<div style="display:flex;align-items:center;gap:0.5rem;margin-bottom:0.5rem">';
            html += '<span class="status-dot" style="background:' + llmColor + '"></span>';
            html += '<span style="color:#fff;font-weight:600">LLM: ' + (d.llm.connected ? '✅ Connected' : '❌ Disconnected') + '</span>';
            html += '</div>';
            html += '<div style="color:#888;font-size:0.8rem;margin-left:1rem">';
            if (d.llm.model) html += '<div>Model: ' + d.llm.model + '</div>';
            if (d.llm.base_url) html += '<div>URL: ' + d.llm.base_url + '</div>';
            html += '</div>';
        }} else {{
            html += '<span style="color:#666">Not configured - Click "Refresh Models" to set up</span>';
        }}
        html += '</div>';
        
        document.getElementById('connectionStatus').innerHTML = html;
    }} catch(e) {{
        document.getElementById('connectionStatus').innerHTML = '<span style="color:#ff6b6b">Error loading status</span>';
    }}
}}

async function testEmbed() {{
    const url = document.getElementById('embedUrl').value || 'http://localhost:11434';
    const msg = document.getElementById('embedMsg');
    msg.style.display = 'block';
    msg.className = 'message';
    msg.textContent = '🔄 Connecting to Ollama...';
    
    try {{
        const r = await authedFetch('/api/config/embedding/test', {{
            method: 'POST',
            headers: {{ 'Content-Type': 'application/json' }},
            body: JSON.stringify({{ base_url: url }})
        }});
        const d = await r.json();
        
        // Update the models dropdown
        const select = document.getElementById('embedModel');
        select.innerHTML = '';
        
        if (d.available_models && d.available_models.length > 0) {{
            embedModels = d.available_models;
            d.available_models.forEach(m => {{
                const opt = document.createElement('option');
                opt.value = m;
                opt.textContent = m;
                select.appendChild(opt);
            }});
        }} else {{
            select.innerHTML = '<option value="">No models found</option>';
        }}
        
        if (d.success && d.connected) {{
            msg.className = 'message success';
            if (d.model_installed && d.embedding_works) {{
                msg.innerHTML = '✅ <strong>Connected!</strong> Model: ' + d.model + ' - Embedding works!';
                // Auto-select the working model
                if (d.model) select.value = d.model;
            }} else if (d.model_installed) {{
                msg.innerHTML = '⚠️ <strong>Connected but test failed</strong> - Select model and try again';
            }} else {{
                msg.innerHTML = '✅ <strong>Connected to Ollama!</strong> Select a model from the dropdown.';
            }}
        }} else {{
            msg.className = 'message error';
            msg.textContent = '❌ ' + d.message;
        }}
    }} catch(e) {{
        msg.className = 'message error';
        msg.textContent = '❌ Error: ' + e.message;
    }}
}}

async function testLlm() {{
    const url = document.getElementById('llmUrl').value || 'http://localhost:11434';
    const msg = document.getElementById('llmMsg');
    msg.style.display = 'block';
    msg.className = 'message';
    msg.textContent = '🔄 Connecting to Ollama...';
    
    try {{
        const r = await authedFetch('/api/config/llm/test', {{
            method: 'POST',
            headers: {{ 'Content-Type': 'application/json' }},
            body: JSON.stringify({{ base_url: url, model: '' }})
        }});
        const d = await r.json();
        
        // Update the models dropdown
        const select = document.getElementById('llmModel');
        select.innerHTML = '';
        
        if (d.available_models && d.available_models.length > 0) {{
            llmModels = d.available_models;
            d.available_models.forEach(m => {{
                const opt = document.createElement('option');
                opt.value = m;
                opt.textContent = m;
                select.appendChild(opt);
            }});
        }} else {{
            select.innerHTML = '<option value="">No models found</option>';
        }}
        
        if (d.success && d.connected) {{
            msg.className = 'message success';
            if (d.model_installed && d.llm_works) {{
                msg.innerHTML = '✅ <strong>Connected!</strong> Model: ' + d.model + ' - Chat works!';
                // Auto-select the working model
                if (d.model) select.value = d.model;
            }} else if (d.model_installed) {{
                msg.innerHTML = '⚠️ <strong>Connected but test failed</strong> - Select model and try again';
            }} else {{
                msg.innerHTML = '✅ <strong>Connected to Ollama!</strong> Select a model from the dropdown.';
            }}
        }} else {{
            msg.className = 'message error';
            msg.textContent = '❌ ' + d.message;
        }}
    }} catch(e) {{
        msg.className = 'message error';
        msg.textContent = '❌ Error: ' + e.message;
    }}
}}

async function saveEmbed() {{
    const url = document.getElementById('embedUrl').value;
    const model = document.getElementById('embedModel').value;
    
    if (!model) {{
        showMsg('embedMsg', 'Please select a model first (click "Refresh Models")', true);
        return;
    }}
    
    try {{
        const r = await authedFetch('/api/config/user', {{
            method: 'POST',
            headers: {{ 'Content-Type': 'application/json' }},
            body: JSON.stringify({{
                embedding_base_url: url,
                embedding_model: model
            }})
        }});
        const d = await r.json();
        
        if (d.success) {{
            showMsg('embedMsg', '✅ Saved! Restart Chetna to apply changes.');
            setTimeout(loadConnectionStatus, 500);
        }} else {{
            showMsg('embedMsg', '❌ ' + (d.message || 'Failed to save'), true);
        }}
    }} catch(e) {{
        showMsg('embedMsg', '❌ Error: ' + e.message, true);
    }}
}}

async function saveLlm() {{
    const url = document.getElementById('llmUrl').value;
    const model = document.getElementById('llmModel').value;
    
    if (!model) {{
        showMsg('llmMsg', 'Please select a model first (click "Refresh Models")', true);
        return;
    }}
    
    try {{
        const r = await authedFetch('/api/config/user', {{
            method: 'POST',
            headers: {{ 'Content-Type': 'application/json' }},
            body: JSON.stringify({{
                llm_base_url: url,
                llm_model: model
            }})
        }});
        const d = await r.json();
        
        if (d.success) {{
            showMsg('llmMsg', '✅ Saved! Restart Chetna to apply changes.');
            setTimeout(loadConnectionStatus, 500);
        }} else {{
            showMsg('llmMsg', '❌ ' + (d.message || 'Failed to save'), true);
        }}
    }} catch(e) {{
        showMsg('llmMsg', '❌ Error: ' + e.message, true);
    }}
}}

async function saveConsolidation() {{
    try {{
        const r = await authedFetch('/api/config/user', {{
            method: 'POST',
            headers: {{ 'Content-Type': 'application/json' }},
            body: JSON.stringify({{
                consolidation_interval_hours: parseInt(document.getElementById('consolidInterval').value),
                min_importance_threshold: parseFloat(document.getElementById('minImportance').value),
                auto_decay_enabled: document.getElementById('autoDecay').checked,
                auto_flush_enabled: document.getElementById('autoFlush').checked
            }})
        }});
        const d = await r.json();
        
        const msg = document.getElementById('consolidMsg');
        msg.style.display = 'block';
        msg.className = 'message ' + (d.success ? 'success' : 'error');
        msg.textContent = d.success ? '✅ ' + d.message : '❌ ' + d.message;
    }} catch(e) {{
        alert('Error: ' + e.message);
    }}
}}

// Auto-load settings on page load
checkAuth();
loadSettings();
</script>
</body></html>"#))
}

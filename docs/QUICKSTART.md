# Chetna Quickstart Guide

**Get Chetna running in 5 minutes**

---

## Prerequisites

You need **one** of these setups:

### Option A: Local Setup (Recommended for Development)
- **Rust 1.70+** - [Install](https://rustup.rs/)
- **Ollama** (optional, for semantic search) - [Install](https://ollama.ai/)

### Option B: Docker (Recommended for Production)
- **Docker & Docker Compose** - [Install](https://docker.com/)

---

## 5-Minute Setup

### Step 1: Clone

```bash
git clone https://github.com/vineetkishore01/Chetna.git
cd Chetna
```

### Step 2: Run Auto-Setup

```bash
./setup.sh --auto
```

This script will:
1. ✅ Check for Rust (install if missing)
2. ✅ Check for Ollama (install if missing)
3. ✅ Pull recommended embedding model (`qwen3-embedding:4b`)
4. ✅ Build Chetna
5. ✅ Start the server

**Wait time:** 5-15 minutes (downloading models is the longest part)

### Step 3: Verify

```bash
curl http://localhost:1987/health
# Should return: OK
```

### Step 4: Open Dashboard

Visit http://localhost:1987 in your browser.

---

## Your First Memory

### Via Web UI

1. Open http://localhost:1987
2. Click "New Memory"
3. Enter: "My name is Vineet and I'm a software engineer"
4. Set importance to 0.9 (high - this is important!)
5. Click "Create"

### Via API

```bash
curl -X POST http://localhost:1987/api/memory \
  -H "Content-Type: application/json" \
  -d '{
    "content": "My name is Vineet and I am a software engineer",
    "importance": 0.9,
    "memory_type": "fact",
    "tags": ["personal", "identity"]
  }'
```

### Via Python

```python
import requests

response = requests.post("http://localhost:1987/api/memory", json={
    "content": "My name is Vineet",
    "importance": 0.9,
    "memory_type": "fact"
})

print(response.json())
```

---

## Test Semantic Search

Now search for that memory using different words:

```bash
curl "http://localhost:1987/api/memory/search?query=who+am+i"
```

**Magic:** Even though you searched "who am i" and stored "My name is Vineet", Chetna finds it because it understands **meaning**, not just keywords.

---

## Build Context for AI

This is the killer feature - assemble memories into AI prompts:

```bash
curl -X POST http://localhost:1987/api/memory/context \
  -H "Content-Type: application/json" \
  -d '{
    "query": "What do you know about the user?",
    "max_tokens": 500
  }'
```

**Response:**
```json
{
  "memories": [...],
  "total_tokens": 45,
  "context": "[fact] My name is Vineet and I am a software engineer (importance: 0.90)"
}
```

Use this `context` in your AI prompt:

```python
context = response.json()["context"]

prompt = f"""You are a helpful assistant with memory of the user.

Relevant memories:
{context}

User: What do you know about me?
Assistant: Based on my memory, {context}"""
```

---

## Connect Your AI Agent

### MCP Protocol (Recommended)

If your agent supports MCP (like OpenClaw, Wolverine):

```python
import requests

def chetna_request(method, params=None):
    """Make MCP request to Chetna"""
    response = requests.post(
        "http://localhost:1987/mcp",
        json={"method": method, "params": params or {}}
    )
    result = response.json()
    if result.get("error"):
        raise Exception(f"Chetna error: {result['error']}")
    return result.get("result", {})

# Usage in your agent
def remember_user_fact(content, importance=0.8):
    return chetna_request("memory_create", {
        "content": content,
        "importance": importance,
        "memory_type": "fact"
    })

def get_user_context(query, max_tokens=500):
    return chetna_request("memory_context", {
        "query": query,
        "max_tokens": max_tokens
    })
```

---

## Common Tasks

### List All Memories

```bash
curl http://localhost:1987/api/memory
```

### Search Memories

```bash
curl "http://localhost:1987/api/memory/search?query=coding+preferences"
```

### Pin Important Memory (Never Delete)

```bash
curl -X POST http://localhost:1987/api/memory/pin/MEMORY_ID
```

### Delete Memory

```bash
curl -X DELETE http://localhost:1987/api/memory/MEMORY_ID
```

### Restore Deleted Memory

```bash
curl -X POST http://localhost:1987/api/memory/restore/MEMORY_ID
```

---

## Configuration

### Change Port

```bash
CHETNA_PORT=3000 ./target/release/chetna
```

### Use Different Embedding Model

Edit `ChetnaData/.env`:

```bash
EMBEDDING_MODEL=nomic-embed-text  # Smaller, faster
```

Then restart Chetna.

### Enable Authentication

Edit `ChetnaData/.env`:

```bash
CHETNA_API_KEY=your_secret_key_here
```

Then use in API calls:

```bash
curl -H "Authorization: Bearer your_secret_key_here" \
  http://localhost:1987/api/memory
```

---

## Troubleshooting

### "Connection refused"

Chetna isn't running. Start it:

```bash
./target/release/chetna
```

### "Ollama error"

Ollama isn't running or model isn't installed:

```bash
# Start Ollama
ollama serve

# Check installed models
ollama list

# Install model
ollama pull qwen3-embedding:4b
```

### "Port already in use"

Something else is using port 1987. Either:
1. Kill the existing process
2. Use a different port: `CHETNA_PORT=3000 ./target/release/chetna`

### Build fails

Ensure Rust is installed and up to date:

```bash
rustup update
cargo clean
cargo build --release
```

---

## Next Steps

1. **Read the [API Reference](api.md)** - Learn all endpoints
2. **Read [Agent Integration](agent-integration.md)** - Connect your AI
3. **Explore the Web UI** - http://localhost:1987
4. **Join Discussions** - https://github.com/vineetkishore01/Chetna/discussions

---

**Need Help?**

- Check [FAQ](FAQ.md)
- Open an [Issue](https://github.com/vineetkishore01/Chetna/issues)
- Email: vineetkishore01@gmail.com

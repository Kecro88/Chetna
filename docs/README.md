# Chetna Documentation

Comprehensive guide for using Chetna as a permanent memory system for AI agents.

---

## Quick Links

- [API Reference](./api.md) - HTTP REST API documentation
- [MCP Protocol](./mcp.md) - Model Context Protocol for agents
- [Agent Integration](./agent-integration.md) - How to integrate with AI agents
- [Test Results](./test-results.md) - Verification and test report

---

## What is Chetna?

Chetna (Hindi: चेतना) means **Consciousness, Awareness, Knowledge**

Chetna is a **permanent memory system for AI agents** that:

1. **Stores** - Remembers user preferences, facts, rules, and experiences
2. **Searches** - Finds relevant memories using semantic search (understands meaning)
3. **Recalls** - Builds context for AI prompts using the Ebbinghaus forgetting curve
4. **Persists** - Memories survive restarts via SQLite

### Key Features

| Feature | Description |
|---------|-------------|
| Semantic Search | Find memories by meaning, not just keywords |
| Context Building | Generate AI prompts with relevant context |
| Memory Types | Facts, preferences, rules, experiences |
| Importance Scoring | AI learns what's important vs. trivial |
| Auto-Decay | Low-importance memories fade over time |
| MCP Protocol | Standard protocol for AI agent integration |

---

## Quick Start

### 1. Run Chetna

```bash
cargo run
```

Server starts at `http://localhost:1987`

### 2. Create a Memory

```bash
curl -X POST http://localhost:1987/api/memory \
  -H "Content-Type: application/json" \
  -d '{
    "content": "User prefers dark mode for coding",
    "importance": 0.9,
    "memory_type": "preference"
  }'
```

### 3. Search Memories

```bash
curl "http://localhost:1987/api/memory/search?query=user+preferences"
```

### 4. Build Context for AI

```bash
curl -X POST http://localhost:1987/api/memory/context \
  -H "Content-Type: application/json" \
  -d '{
    "query": "What are user preferences?",
    "max_tokens": 500
  }'
```

---

## Architecture

```
┌─────────────────────────────────────────────────────┐
│                    Chetna                             │
├─────────────────────────────────────────────────────┤
│  ┌──────────┐  ┌──────────┐  ┌──────────────────┐  │
│  │  HTTP    │  │   MCP    │  │    Web UI        │  │
│  │   API    │  │ Server   │  │  (Dashboard)     │  │
│  └────┬─────┘  └────┬─────┘  └────────┬─────────┘  │
│       │             │                  │           │
│       └─────────────┼──────────────────┘           │
│                     ▼                              │
│  ┌────────────────────────────────────────────┐  │
│  │              Brain (Memory Engine)           │  │
│  │  ┌───────────┐  ┌───────────┐  ┌─────────┐  │  │
│  │  │ Embedder  │  │Synthesis  │  │Scheduler│  │  │
│  │  └───────────┘  └───────────┘  └─────────┘  │  │
│  └────────────────────┬─────────────────────────┘  │
│                      ▼                            │
│  ┌──────────┐  ┌──────────┐  ┌──────────────┐   │
│  │ SQLite   │  │   LRU    │  │  Embedding   │   │
│  │    DB    │  │  Cache   │  │    Cache     │   │
│  └──────────┘  └──────────┘  └──────────────┘   │
└─────────────────────────────────────────────────────┘
```

### What Was Removed (v0.2.0)

To keep Chetna lean and focused, the following unused features were removed:

- **Skills System** - API endpoints existed but no execution backend
- **Procedures System** - Returned fake success, no actual execution
- **Multi-modal Memory** - Stub functions with no real processing
- **REM Consolidation** - Neuroscience theater, no real implementation
- **Unused Dependencies** - nalgebra, async-trait, tracing-appender, thiserror

### How It Works

1. **Memory Creation**: When you create a memory, Chetna:
   - Stores the content in SQLite
   - Generates an embedding vector using the configured embedding model
   - Calculates importance/valence/arousal scores
   - Saves everything to the database

2. **Semantic Search**: When you search, Chetna:
   - Embeds your query using the same embedding model
   - Calculates cosine similarity between query and all memory vectors
   - Applies Ebbinghaus recall scoring (importance + recency + access count)
   - Returns sorted results

3. **Context Building**: When building context, Chetna:
   - Performs semantic search with the query
   - Ranks results by recall score
   - Formats memories as "[type] content (importance: X.XX)"
   - Limits to max_tokens

---

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `CHETNA_PORT` | 1987 | Server port |
| `CHETNA_DB_PATH` | ./data/chetna.db | Database path |
| `CHETNA_API_KEY` | - | API key for authentication |
| `EMBEDDING_PROVIDER` | ollama | ollama, openai, google |
| `EMBEDDING_MODEL` | nomic-embed-text | Embedding model |
| `EMBEDDING_API_KEY` | - | API key for cloud providers |
| `EMBEDDING_BASE_URL` | http://localhost:11434 | Ollama URL |
| `LLM_PROVIDER` | ollama | For auto-scoring |
| `LLM_MODEL` | llama3.2 | LLM model |

---

## Security

### Authentication

When `CHETNA_API_KEY` is set, all API endpoints (except `/health` and `/`) require authentication:

```bash
curl http://localhost:1987/api/memory \
  -H "Authorization: Bearer YOUR_API_KEY"
```

### Web UI

The web dashboard requires API key when authentication is enabled. Enter the key in the banner at the top of the page.

---

## For More Information

- [API Reference](./api.md) - Complete REST API documentation
- [MCP Protocol](./mcp.md) - Model Context Protocol tools
- [Agent Integration](./agent-integration.md) - Python/JavaScript examples
- [Test Results](./test-results.md) - Verified test report

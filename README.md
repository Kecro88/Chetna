# 🧠 Chetna - AI Agent Memory System

> **Chetna** (Hindi: चेतना) = Consciousness, Awareness

A production-ready **dynamic context builder** for AI agents. Chetna stores, retrieves, and assembles relevant memories into AI prompts - enabling persistent memory across conversations.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://rustup.rs/)
[![MCP](https://img.shields.io/badge/MCP-Compatible-blue.svg)](https://modelcontextprotocol.io/)

---

## The Problem Chetna Solves

```
Without Chetna:
User: "My name is Vineet, I prefer dark mode"
AI:   "Got it! Nice preferences."

[conversation ends - memory lost]

User: "What's my name? What's my UI preference?"
AI:   "I don't know." ❌
```

```
With Chetna:
User: "My name is Vineet, I prefer dark mode"
AI:   "Got it! Nice preferences."
       → Chetna stores: [name: Vineet, preference: dark mode]

[conversation ends]

User: "What's my name? What's my UI preference?"
AI:   → Queries Chetna context
       "Your name is Vineet and you prefer dark mode!" ✅
```

---

## What Chetna Offers

| Feature | Description |
|---------|-------------|
| **Semantic Search** | Find memories by meaning, not keywords. "owner" finds "human is Vineet", "prefers dark mode" finds "likes dark theme" |
| **Context Building** | Automatically assemble relevant memories into token-limited AI prompts |
| **Importance Scoring** | Critical memories (0.7-1.0) persist; trivial ones (0.0-0.3) decay and get flushed |
| **Memory Types** | Categorize as facts, preferences, rules, experiences, skills |
| **Sessions** | Group memories by conversation/context |
| **Skills & Procedures** | Store and execute reusable agent procedures |
| **Pinning** | Pin critical memories to prevent deletion |
| **Categories** | Organize memories with custom categories |
| **Emotional Memory** | Track valence (-1 to +1) and arousal (0-1) for richer recall |
| **Auto-Maintenance** | Ebbinghaus forgetting curve + auto-flush of low-importance memories |
| **MCP Protocol** | Connect any MCP-compatible agent (OpenClaw, Wolverine, Claude Desktop) |
| **Python SDK** | Simple Python client for agent integration |
| **Web Dashboard** | Visual memory management at http://localhost:1987 |

---

## Use Cases

### 1. Customer Support Bot

A support agent that remembers user context across conversations:

```python
# When user says "My order hasn't arrived"
context = client.memory.build_context(
    query="user order history delivery",
    max_tokens=500
)
# → Retrieves: "User ordered on Jan 15, shipping to NYC, email is john@example.com"
```

**What happens:** The bot knows who the user is, their order history, previous issues - without asking again.

### 2. Personal AI Assistant

An AI that remembers your preferences indefinitely:

```python
# You tell it once: "I prefer code reviews in the morning"
client.memory.create(
    content="User prefers code reviews before noon",
    importance=0.85,
    memory_type="preference"
)

# Months later, when you submit a PR:
context = client.memory.build_context(query="code review preferences")
# → "User prefers code reviews in the morning"
```

**What happens:** You never need to repeat yourself. The AI recalls your working preferences, tools you like, projects you've worked on.

### 3. Developer Copilot

An agent that learns codebase conventions:

```python
# Agent observes: "Team uses pytest for testing"
client.memory.create(
    content="Project uses pytest, not unittest",
    importance=0.8,
    memory_type="rule",
    tags=["project", "testing"]
)

# Later when writing tests:
results = client.memory.search("testing framework conventions")
# → Knows to use pytest
```

**What happens:** The agent learns project conventions, coding standards, team preferences - making it more helpful over time.

### 4. Research Assistant

An agent that builds knowledge from multiple sources:

```python
# User shares a paper, agent extracts key points
client.memory.create(
    content="Paper: Attention Is All You Need - introduces Transformer architecture",
    importance=0.9,
    memory_type="fact",
    tags=["research", "ml", "transformer"]
)

# Later:
context = client.memory.build_context(query="transformer architecture")
# → Compiles all stored knowledge about transformers
```

**What happens:** Builds a growing knowledge base from research, conversations, and documents.

### 5. Multi-Tenant SaaS Assistant

Each user gets personalized context:

```python
# Per-user session
session = client.session.create(name=f"user-{user_id}")

# Store user-specific preferences in their session
client.memory.create(
    content=f"User {user_id} prefers {format} format exports",
    importance=0.75,
    session_id=session["id"]
)

# Context is built from user's session only
context = client.memory.build_context(
    query="export preferences",
    session_id=session["id"]
)
```

**What happens:** Each user gets personalized AI that remembers their specific preferences.

---

## Quick Start

### Single Command Setup

```bash
./install.sh
```

The interactive script will:
- ✅ Check if Chetna is already running
- ✅ Ask: Docker or Local?
- ✅ Check/install Rust if needed
- ✅ Check/install/configure Ollama
- ✅ Pull embedding model
- ✅ Build and start Chetna

**Time:** 5-15 minutes

---

## Access Points

| Interface | URL | Description |
|-----------|-----|-------------|
| **Dashboard** | http://localhost:1987 | Web UI for memory management |
| **REST API** | http://localhost:1987/api | Full REST API |
| **MCP** | http://localhost:1987/mcp | Model Context Protocol |
| **Health** | http://localhost:1987/health | Health check |

---

## API Examples

### REST API

```bash
# Create a memory
curl -X POST http://localhost:1987/api/memory \
  -H "Content-Type: application/json" \
  -d '{
    "content": "User prefers dark mode UI",
    "importance": 0.85,
    "memory_type": "preference",
    "tags": ["ui", "theme"]
  }'

# Semantic search (by meaning)
curl "http://localhost:1987/api/memory/search?query=what+theme+preferences&limit=5"

# Build context for AI prompt
curl -X POST http://localhost:1987/api/memory/context \
  -H "Content-Type: application/json" \
  -d '{"query": "user preferences", "max_tokens": 1000}'

# List all memories
curl http://localhost:1987/api/memory

# Pin a memory (protect from deletion)
curl -X POST http://localhost:1987/api/memory/pin/{memory_id}

# Delete a memory (soft delete)
curl -X DELETE http://localhost:1987/api/memory/{memory_id}

# Create a session
curl -X POST http://localhost:1987/api/session \
  -H "Content-Type: application/json" \
  -d '{"name": "Customer Support Chat", "agent_id": "support-bot"}'

# Store a skill
curl -X POST http://localhost:1987/api/skill \
  -H "Content-Type: application/json" \
  -d '{
    "name": "debug_http",
    "description": "Debug HTTP requests",
    "code": "import pdb; pdb.set_trace()"
  }'

# Run auto-maintenance (decay + flush)
curl -X POST http://localhost:1987/api/memory/decay
curl -X POST http://localhost:1987/api/memory/flush -d '{"threshold": 0.1}'
```

### Python SDK

```python
from chetna import Chetna

client = Chetna("http://localhost:1987")

# Store a memory
memory = client.memory.create(
    content="User is a Python developer, prefers VS Code",
    importance=0.9,
    memory_type="fact",
    tags=["profession", "coding", "tools"]
)

# Semantic search
results = client.memory.search("what IDE does user prefer")
for m in results:
    print(f"  {m.content} (importance: {m.importance})")

# Build context for AI
context = client.memory.build_context(
    query="user preferences",
    max_tokens=500
)
print(context["context"])

# Batch create memories
client.memory.batch_create([
    {"content": "Likes coffee", "importance": 0.7},
    {"content": "Allergic to peanuts", "importance": 0.95},
])

# Pin memory
client.memory.pin(memory_id)

# Sessions
session = client.session.create(name="coding-session")
client.memory.create(content="Working on API", session_id=session["id"])

# Skills
client.skill.create(
    name="debug_request",
    description="Debug HTTP request",
    code="import pdb; pdb.set_trace()"
)
```

### MCP Protocol

```json
// Create memory
{"method": "memory_create", "params": {"content": "...", "importance": 0.8}}

// Semantic search
{"method": "memory_search", "params": {"query": "user preferences"}}

// Context building
{"method": "memory_context", "params": {"query": "what is user doing", "max_tokens": 1000}}

// List memories
{"method": "memory_list", "params": {"limit": 50}}

// Delete memory
{"method": "memory_delete", "params": {"id": "memory-uuid"}}

// Sessions
{"method": "session_create", "params": {"name": "my-session"}}

// Skills
{"method": "skill_list"}
{"method": "skill_execute", "params": {"name": "debug_request"}}
```

---

## Core Concepts

### Memory Types

| Type | Use Case | Example |
|------|----------|---------|
| `fact` | Factual information | "User's name is Vineet" |
| `preference` | User preferences | "Prefers dark mode" |
| `rule` | Rules/guidelines | "Never share passwords" |
| `experience` | Past experiences | "Had great meeting today" |
| `skill_learned` | Learned skills | "Knows Python, Rust" |

### Importance Scoring

| Range | Description |
|-------|-------------|
| **0.0-0.3** | Low importance - candidates for auto-flush |
| **0.3-0.7** | Medium importance - normal retention |
| **0.7-1.0** | High importance - protected from deletion |

### Emotional Dimensions

| Dimension | Range | Description |
|-----------|-------|-------------|
| **Valence** | -1.0 to +1.0 | Negative (sad/angry) → Positive (happy) |
| **Arousal** | 0.0 to 1.0 | Calm/low intensity → Excited/high intensity |

### Recall Scoring Formula

When searching, Chetna combines multiple signals:

```
Recall Score = 
    Similarity × 35%    # Semantic relevance to query
    Importance × 30%    # Critical memories weighted higher
    Recency × 15%       # Recent memories more accessible
    Access Frequency × 10%  # Frequently accessed = important
    Emotion × 10%        # Emotional content sticks
```

---

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        AI Agent                                  │
│              (Claude, OpenClaw, Custom)                         │
│                    │                                             │
│                    │ LLM + Context                                │
│                    ▼                                             │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │              CHETNA (Memory System)                     │    │
│  │                                                            │    │
│  │  ┌─────────────┬──────────────┬──────────────┐          │    │
│  │  │  REST API   │     MCP      │   Web UI     │          │    │
│  │  └──────┬──────┴───────┬──────┴───────┬──────┘          │    │
│  │         │             │               │                    │    │
│  │         └─────────────┼───────────────┘                    │    │
│  │                       ▼                                     │    │
│  │  ┌──────────────────────────────────────────────────────┐   │    │
│  │  │              Brain (Memory Engine)                   │   │    │
│  │  │                                                       │   │    │
│  │  │  ┌──────────────┐    ┌──────────────┐               │   │    │
│  │  │  │   Semantic   │    │   Keyword    │               │   │    │
│  │  │  │    Search    │    │    Search    │               │   │    │
│  │  │  │  (Embeddings)│    │   (FTS5)     │               │   │    │
│  │  │  └──────┬───────┘    └──────┬───────┘               │   │    │
│  │  │         │                   │                        │   │    │
│  │  │         └────────┬──────────┘                        │   │    │
│  │  │                  ▼                                    │   │    │
│  │  │  ┌────────────────────────────────────────────────┐  │   │    │
│  │  │  │        Human-Like Recall Scoring               │  │   │    │
│  │  │  │   Similarity + Importance + Recency + Access  │  │   │    │
│  │  │  └────────────────────────────────────────────────┘  │   │    │
│  │  │                                                       │   │    │
│  │  │  ┌────────────────────────────────────────────────┐  │   │    │
│  │  │  │        Context Builder                        │  │   │    │
│  │  │  │   Token-limited prompt assembly               │  │   │    │
│  │  │  └────────────────────────────────────────────────┘  │   │    │
│  │  └──────────────────────────────────────────────────────┘   │    │
│  │                           │                                  │    │
│  │                           ▼                                  │    │
│  │  ┌──────────────────────────────────────────────────────┐   │    │
│  │  │              SQLite Database                         │   │    │
│  │  │                                                      │   │    │
│  │  │  Tables: memories, sessions, skills, procedures,    │   │    │
│  │  │          relationships, embedding_cache              │   │    │
│  │  └──────────────────────────────────────────────────────┘   │    │
│  └─────────────────────────────────────────────────────────┘    │
│                                                                   │
└───────────────────────────────────────────────────────────────────┘
```

---

## Configuration

Create `ChetnaData/.env`:

```bash
# Server
CHETNA_PORT=1987
CHETNA_DB_PATH=./ChetnaData/chetna.db

# Embeddings (REQUIRED for semantic search)
EMBEDDING_PROVIDER=ollama
EMBEDDING_MODEL=qwen3-embedding:4b
EMBEDDING_BASE_URL=http://localhost:11434

# LLM (optional - for future features)
LLM_PROVIDER=ollama
LLM_MODEL=qwen3.5:4b
LLM_BASE_URL=http://localhost:11434

# Maintenance (auto-decay and flush)
MAINTENANCE_INTERVAL=6        # Hours between maintenance runs
AUTO_DECAY_ENABLED=true       # Apply Ebbinghaus forgetting curve
AUTO_FLUSH_ENABLED=true      # Auto-delete low-importance memories
MIN_IMPORTANCE_THRESHOLD=0.1  # Delete below this importance

# Security (optional)
# CHETNA_API_KEY=your_secret_key
```

### Supported Embedding Models

| Provider | Models |
|----------|--------|
| **Ollama** | `nomic-embed-text`, `mxbai-embed-large`, `gemma3-embed-e2b`, `bge-m3`, `qwen3-embedding:4b` |
| **OpenAI** | `text-embedding-3-small`, `text-embedding-3-large` |
| **Google** | `gemini-embedding-001`, `gemini-embedding-2` |
| **OpenRouter** | Any OpenAI-compatible model |

---

## Memory Maintenance

Chetna provides automated maintenance (can be disabled):

### Auto-Decay (Ebbinghaus Forgetting Curve)

Based on psychological research - memories naturally fade over time unless reinforced:

```
new_importance = importance × e^(-hours/stability) × access_boost
```

Stability varies by memory type:
- `system`: 10,000 hours (nearly permanent)
- `skill_learned`: 336 hours (2 weeks)
- `preference`: 720 hours (1 month)
- `fact`: 168 hours (1 week)
- `rule`: 240 hours (10 days)
- `experience`: 24 hours (1 day)

### Auto-Flush

Low-importance memories (below threshold) are periodically deleted.

### Manual Maintenance

```bash
# Apply decay now
curl -X POST http://localhost:1987/api/memory/decay

# Flush low-importance memories
curl -X POST http://localhost:1987/api/memory/flush \
  -d '{"threshold": 0.1}'
```

---

## Skills & Procedures

Store reusable code snippets that agents can execute:

```python
# Create skill
client.skill.create(
    name="analyze_error",
    description="Analyze error and suggest fix",
    code='''
def analyze(error_msg):
    if "Timeout" in error_msg:
        return "Increase timeout or check network"
    if "Auth" in error_msg:
        return "Check API key validity"
    return "Review error details"
'''
)

# List skills
skills = client.skill.list()

# Execute skill (returns code for agent to run)
result = client.skill.execute("analyze_error", params={"error_msg": str(e)})
```

---

## Sessions

Group memories by conversation or context:

```python
# Create session
session = client.session.create(name="Customer Support - Ticket #123")

# Store memory in session
client.memory.create(
    content="Customer reported login issue",
    session_id=session["id"],
    importance=0.8
)

# List sessions
sessions = client.session.list()

# End session
client.session.end(session["id"])
```

---

## Development

```bash
# Build
cargo build --release

# Run
cargo run

# Test
cargo test

# Format
cargo fmt

# Lint
cargo clippy

# Run with custom port
CHETNA_PORT=3000 cargo run
```

---

## Documentation

| Document | Description |
|----------|-------------|
| [Quickstart](docs/QUICKSTART.md) | 5-minute setup tutorial |
| [API Reference](docs/api.md) | Complete REST API docs |
| [MCP Reference](docs/mcp.md) | Model Context Protocol guide |
| [Agent Integration](docs/agent-integration.md) | AI agent setup guide |
| [Technical Spec](docs/SPEC.md) | Architecture & database schema |

---

## Performance

| Operation | Target |
|-----------|--------|
| Memory creation | <10ms (with embedding) |
| Semantic search | <100ms (10K memories) |
| Context building | <200ms |
| Database size | <1GB per 100K memories |

---

## Roadmap

| Version | Features | Status |
|---------|----------|--------|
| **v0.1** | Core memory, semantic search, MCP | ✅ Released |
| **v0.2** | Web UI, sessions, skills, batch ops | ✅ Released |
| **v0.3** | Context optimization, better embeddings | ✅ Released |
| **v1.0** | Production hardening | 📋 Planned |

---

## Credits

- **Wolverine** - Memory architecture inspiration
- **Engram** - Session management concepts
- **Ollama** - Local AI runtime

---

## License

Chetna is released under the **MIT License** with trademark protections.

- **Code**: Free to use, modify, and distribute (see [LICENSE](LICENSE))
- **Trademark**: "Chetna" is a trademark of Vineet Kishore (see [TRADEMARK.md](TRADEMARK.md))

### Quick Summary

| Use Case | Permission Required? |
|----------|---------------------|
| Using Chetna in your app | ❌ No |
| Modifying Chetna for internal use | ❌ No |
| Distributing modified Chetna | ❌ No (with attribution) |
| Offering "Chetna Cloud" hosting | ✅ Yes |
| Naming your fork "Chetna Enterprise" | ✅ Yes |
| Using Chetna logo in your product | ✅ Yes |
| Claiming official endorsement | ✅ Yes |

**In short**: Use it freely, give credit, don't impersonate, don't compete on the name.

---

## Trademark

**"Chetna"** (Hindi: चेतना) is a trademark of Vineet Kishore.

You may:
- ✅ Use Chetna in your projects (personal or commercial)
- ✅ Modify the code for your own use
- ✅ Say "powered by Chetna" or "uses Chetna"

You may not:
- ❌ Call your modified version "Chetna"
- ❌ Offer "Chetna Hosting" or similar competing services
- ❌ Use the Chetna name in a way that suggests endorsement

See [TRADEMARK.md](TRADEMARK.md) for full guidelines.

---

**Chetna** - Give your AI agents permanent memory

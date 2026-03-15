# 🧠 Chetna - AI Memory System

> **Chetna** (Hindi: चेतना) = Consciousness, Awareness

A production-ready memory system for AI agents that combines semantic search with human-like recall scoring. Built in Rust for performance, designed for seamless AI integration.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://rustup.rs/)
[![MCP](https://img.shields.io/badge/MCP-Compatible-blue.svg)](https://modelcontextprotocol.io/)

---

## What is Chetna?

Chetna is a **long-term memory system for AI agents**. It solves a fundamental problem: AI assistants have no persistent memory between conversations.

### The Problem

```
Without Chetna:
User: "My name is Vineet"
AI:   "Nice to meet you, Vineet!"

[conversation ends]

User: "What's my name?"
AI:   "I don't know your name."  ❌
```

```
With Chetna:
User: "My name is Vineet"
AI:   "Nice to meet you, Vineet!"
      → Stores memory via Chetna

[conversation ends]

User: "What's my name?"
AI:   → Queries Chetna for context
      "Your name is Vineet!"  ✅
```

### What Chetna Does

| Feature | Description |
|---------|-------------|
| **Semantic Search** | Find memories by meaning, not keywords ("owner" finds "human is Vineet") |
| **Importance Scoring** | Critical memories (name, identity) persist; trivial ones decay |
| **Context Building** | Assemble relevant memories into AI prompts automatically |
| **MCP Protocol** | Any MCP-compatible agent (OpenClaw, Wolverine) connects instantly |
| **Human-Like Recall** | Combines similarity + importance + recency + frequency + emotion |

---

## Quick Start

### Single Command Setup

```bash
./install.sh
```

That's it! The interactive script will:
- ✅ Check if Chetna is already running
- ✅ Ask: Docker or Local?
- ✅ Check/install Rust if needed
- ✅ Check/install/configure Ollama (local or remote)
- ✅ Pull embedding model
- ✅ Build and start Chetna

**Time:** 5-15 minutes (depending on setup choices)

---

## Access

Once running:

| Interface | URL | Description |
|-----------|-----|-------------|
| **Dashboard** | http://localhost:1987 | Web UI for memory management |
| **API** | http://localhost:1987/api | REST API |
| **MCP** | http://localhost:1987/mcp | Model Context Protocol |
| **Health** | http://localhost:1987/health | Health check |

---

## AI Agent Integration

### For AI Agents (Fully Autonomous)

AI agents can set up Chetna **completely autonomously**:

```bash
# Clone and auto-setup
git clone https://github.com/vineetkishore01/Chetna.git
cd Chetna
./install.sh --auto
```

**What `--auto` does:**
1. ✅ Checks if Chetna already running
2. ✅ Uses Docker if available, otherwise local
3. ✅ Auto-installs Rust (if needed)
4. ✅ Auto-installs Ollama (if needed)
5. ✅ Pulls default embedding model
6. ✅ Builds and starts Chetna
7. ✅ Verifies health

**With custom configuration:**
```bash
export CHETNA_PORT=3000
export OLLAMA_URL=http://192.168.1.100:11434
export EMBEDDING_MODEL=nomic-embed-text
./install.sh --auto
```

**AI Agent Python Example:**
```python
async def setup_chetna():
    """Fully autonomous AI agent setup"""

    # Clone repo
    await shell("git clone https://github.com/vineetkishore01/Chetna.git")
    os.chdir("Chetna")

    # Auto-setup
    result = await shell("./install.sh --auto")

    if result.returncode == 0:
        # Verify running
        response = await http.get("http://localhost:1987/health")
        return response.text == "OK"
    return False
```

See [AGENT-INTEGRATION.md](docs/AGENT-INTEGRATION.md) for complete code.

### REST API

```bash
# Create memory
curl -X POST http://localhost:1987/api/memory \
  -H "Content-Type: application/json" \
  -d '{"content": "User prefers dark mode", "importance": 0.8}'

# Search memories
curl "http://localhost:1987/api/memory/search?query=dark+mode"

# Build context for AI
curl -X POST http://localhost:1987/api/memory/context \
  -H "Content-Type: application/json" \
  -d '{"query": "user preferences", "max_tokens": 500}'
```

### Python SDK

```python
from chetna import ChetnaClient

client = ChetnaClient("http://localhost:1987")

# Store memory
memory = client.create_memory(
    content="User is a Python developer",
    importance=0.9,
    tags=["profession", "coding"]
)

# Retrieve context
context = client.build_context("What does user do?")
# Returns: "[fact] User is a Python developer (importance: 0.90)"
```

---

## Core Concepts

### Memory Types

| Type | Use Case | Example |
|------|----------|---------|
| `fact` | Factual information | "User's name is Vineet" |
| `preference` | User preferences | "Prefers dark mode" |
| `rule` | Rules/constraints | "Never share personal data" |
| `experience` | Past experiences | "Had great meeting today" |
| `skill_learned` | Learned skills | "Knows Python" |

### Importance Scoring

Memories are scored on multiple dimensions:

| Score | Range | Meaning |
|-------|-------|---------|
| **Importance** | 0.0-1.0 | How critical (1.0 = never forget) |
| **Valence** | -1.0 to 1.0 | Emotional tone (negative to positive) |
| **Arousal** | 0.0-1.0 | Emotional intensity (calm to excited) |

### Human-Like Recall

When searching, Chetna doesn't just return "most similar" - it scores memories like human brains do:

```
Recall Score = 
    Similarity × 40% +     # How relevant to query
    Importance × 25% +     # Critical memories stick
    Recency × 15% +        # Recent = accessible
    Access × 10% +         # Frequently used
    Emotion × 10%          # Emotional impact
```

---

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      AI Agent                                │
│                   (OpenClaw, etc.)                           │
└─────────────────────┬───────────────────────────────────────┘
                      │ MCP Protocol
                      ▼
┌─────────────────────────────────────────────────────────────┐
│                    CHETNA                                    │
│  ┌─────────────┬──────────────┬──────────────┐             │
│  │  REST API   │     MCP      │   Web UI     │             │
│  └──────┬──────┴───────┬──────┴───────┬──────┘             │
│         │             │               │                     │
│         └─────────────┼───────────────┘                     │
│                       ▼                                     │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              Brain (Memory Engine)                    │  │
│  │  ┌──────────────┐    ┌──────────────┐               │  │
│  │  │   Semantic   │    │   Keyword    │               │  │
│  │  │    Search    │    │    Search    │               │  │
│  │  └──────┬───────┘    └──────┬───────┘               │  │
│  │         │                   │                        │  │
│  │         └────────┬──────────┘                        │  │
│  │                  ▼                                   │  │
│  │  ┌────────────────────────────────────────────────┐  │  │
│  │  │        Human-Like Recall Scoring               │  │  │
│  │  │  Similarity + Importance + Recency + Access   │  │  │
│  │  └────────────────────────────────────────────────┘  │  │
│  └──────────────────────────────────────────────────────┘  │
│                       │                                     │
│                       ▼                                     │
│  ┌──────────────────────────────────────────────────────┐  │
│  │              SQLite Database                          │  │
│  │  Memories | Sessions | Embeddings | Cache            │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

---

## Documentation

| Document | Description |
|----------|-------------|
| [Quickstart Guide](docs/QUICKSTART.md) | 5-minute setup tutorial |
| [API Reference](docs/api.md) | Complete REST API documentation |
| [MCP Reference](docs/mcp.md) | Model Context Protocol guide |
| [Agent Integration](docs/agent-integration.md) | AI agent setup guide |
| [Architecture](docs/manual.md) | Detailed system design |

---

## Configuration

Create `ChetnaData/.env`:

```bash
# Server
CHETNA_PORT=1987
CHETNA_DB_PATH=./ChetnaData/chetna.db

# Embeddings (for semantic search)
EMBEDDING_PROVIDER=ollama
EMBEDDING_MODEL=qwen3-embedding:4b
EMBEDDING_BASE_URL=http://localhost:11434

# LLM (for auto-scoring)
LLM_PROVIDER=ollama
LLM_MODEL=qwen3.5:4b

# Memory management
CONSOLIDATION_INTERVAL=6        # Hours between auto-consolidation
AUTO_DECAY_ENABLED=true         # Enable forgetting curve
AUTO_FLUSH_ENABLED=true         # Auto-delete low-importance
MIN_IMPORTANCE_THRESHOLD=0.1    # Delete threshold

# Security (optional)
# CHETNA_API_KEY=your_secret_key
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
```

---

## Roadmap

| Version | Features | Status |
|---------|----------|--------|
| **v0.1** | Core memory, semantic search, MCP | ✅ Released |
| **v0.2** | Web UI, auth, consolidation | ✅ Released |
| **v0.3** | Contradiction detection, LLM re-scoring | 🚧 In Progress |
| **v1.0** | Multi-agent sync, encryption | 📋 Planned |

---

## Credits

- **Wolverine** - Memory architecture inspiration
- **Engram** - Session management concepts
- **CMA-COS** - Community feedback on memory layers

---

## License

MIT License - See [LICENSE](LICENSE) for details.

---

## Support

- **Issues:** https://github.com/vineetkishore01/Chetna/issues
- **Discussions:** https://github.com/vineetkishore01/Chetna/discussions
- **Email:** vineetkishore01@gmail.com

---

**Made with ❤️ for the AI agent ecosystem**

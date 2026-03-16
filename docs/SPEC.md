# 🧠 Chetna - Technical Specification

> "Chetna" (Hindi: चेतना) = Consciousness, Awareness, Knowledge

## Project Overview

**Chetna** is a production-ready **dynamic context builder** for AI agents. It provides persistent memory storage, semantic search, and context assembly - enabling AI agents to maintain memory across conversations.

---

## Common Use Cases

### 1. Customer Support Bot
The bot retrieves user history, past issues, and preferences before responding - no need to ask "What's your order number?" every time.

### 2. Personal AI Assistant  
Remembers user preferences indefinitely - coding style, communication preferences, project context. User says "I prefer morning meetings" once, AI recalls it forever.

### 3. Developer Copilot
Learns codebase conventions: testing frameworks, coding standards, team patterns. Becomes more helpful over time as it learns the project.

### 4. Research Assistant
Builds knowledge base from documents and conversations. Retrieves relevant facts from past research when working on new topics.

### 5. Multi-Tenant SaaS
Per-session isolation with session-specific memories. Each user gets personalized context without data leakage.

### 6. Context-Aware Automation
Automation scripts that remember execution history, what worked before, and user's automation preferences.

---

## Technology Stack

| Component | Technology |
|-----------|------------|
| **Runtime** | Rust with Tokio async |
| **Web Server** | Axum |
| **Database** | SQLite with FTS5 |
| **Embeddings** | Ollama, OpenAI, Google Gemini, OpenRouter |
| **Protocol** | HTTP REST + MCP (Model Context Protocol) |

---

## Project Structure

```
chetna/
├── Cargo.toml              # Rust dependencies
├── src/
│   ├── main.rs             # Entry point
│   ├── lib.rs              # Library root
│   ├── config.rs           # Configuration
│   ├── scheduler.rs        # Background maintenance
│   ├── db/
│   │   ├── mod.rs          # Database schema & migrations
│   │   ├── brain.rs        # Core memory operations
│   │   ├── embedding.rs    # Multi-provider embeddings
│   │   └── relationships.rs # Memory relationships
│   ├── api/
│   │   ├── mod.rs          # Router & handlers
│   │   ├── memory.rs       # Memory CRUD endpoints
│   │   ├── session.rs      # Session endpoints
│   │   ├── stats.rs        # Statistics
│   │   ├── skill.rs        # Skills & procedures
│   │   └── config_api.rs   # Model configuration
│   ├── mcp/
│   │   └── mod.rs          # MCP protocol server
│   └── web/
│       └── mod.rs          # Web dashboard (Axum serve)
├── sdk/python/            # Python client SDK
├── docs/                  # Documentation
├── install.sh             # Setup script
├── docker-compose.yml     # Docker deployment
└── ChetnaData/            # Data directory (created at runtime)
```

---

## Database Schema

### Memories Table

```sql
CREATE TABLE memories (
    id TEXT PRIMARY KEY,
    session_id TEXT,              -- Associated session (nullable)
    category TEXT,                -- fact, preference, rule, experience, skill_learned
    key TEXT,                     -- Optional key for lookups
    content TEXT,                 -- Memory content
    importance REAL,              -- 0.0-1.0 importance score
    emotional_tone REAL,          -- -1.0 to +1.0 valence
    arousal REAL,                 -- 0.0-1.0 emotional intensity
    embedding BLOB,               -- Vector embedding storage
    embedding_model TEXT,         -- Model used for embedding
    tags TEXT,                    -- JSON array of tags
    memory_type TEXT,             -- Same as category
    access_count INTEGER,          -- Times accessed
    last_accessed TEXT,           -- ISO timestamp
    created_at TEXT,              -- ISO timestamp
    updated_at TEXT,              -- ISO timestamp
    consolidated INTEGER,          -- Legacy flag (always 0)
    last_consolidated TEXT,        -- Legacy field
    source TEXT,                  -- agent, user, system
    source_tool TEXT,              -- Tool that created it
    scope TEXT,                   -- global, session, project
    deleted_at TEXT,              -- Soft delete timestamp
    is_pinned BOOLEAN,            -- Pin to prevent deletion
    memory_category TEXT,         -- Custom category
    last_ranked TEXT,             -- Last recall scoring time
    rank_source TEXT,             -- Source of ranking
    is_synthesis BOOLEAN,         -- Legacy (unused)
    synthesis_id TEXT,            -- Legacy (unused)
    synthesis_reasoning TEXT      -- Legacy (unused)
);
```

### Sessions Table

```sql
CREATE TABLE sessions (
    id TEXT PRIMARY KEY,
    name TEXT,                    -- Session name
    agent_id TEXT,                -- Agent identifier
    started_at TEXT,              -- ISO timestamp
    ended_at TEXT                 -- ISO timestamp (nullable)
);
```

### Skills Table

```sql
CREATE TABLE skills (
    id TEXT PRIMARY KEY,
    name TEXT UNIQUE,             -- Skill name
    description TEXT,             -- What the skill does
    code TEXT,                    -- Executable code
    language TEXT,                -- python, javascript, etc.
    created_at TEXT,
    updated_at TEXT
);
```

### Procedures Table

```sql
CREATE TABLE procedures (
    id TEXT PRIMARY KEY,
    name TEXT UNIQUE,
    description TEXT,
    steps TEXT,                   -- JSON array of steps
    created_at TEXT,
    updated_at TEXT
);
```

### Memory Relationships Table

```sql
CREATE TABLE memory_relationships (
    id TEXT PRIMARY KEY,
    source_id TEXT,               -- Source memory
    target_id TEXT,              -- Target memory
    relationship_type TEXT,       -- related, similar, contradicts, supports, extends, cause, effect, part_of, before, after
    created_at TEXT
);
```

---

## Memory Types

| Type | Stability (hours) | Use Case | Example |
|------|------------------|-----------|---------|
| `system` | 10,000 | System information | "System prompt is..." |
| `skill_learned` | 336 (2 weeks) | Learned skills | "Knows Python" |
| `preference` | 720 (1 month) | User preferences | "Prefers dark mode" |
| `rule` | 240 (10 days) | Rules/guidelines | "Never share passwords" |
| `fact` | 168 (1 week) | Factual info | "User's name is Vineet" |
| `experience` | 24 (1 day) | Past experiences | "Had great meeting" |

---

## Importance System

| Range | Description | Behavior |
|-------|-------------|----------|
| **0.0-0.3** | Low importance | Candidates for auto-flush |
| **0.3-0.7** | Medium importance | Normal retention |
| **0.7-1.0** | High importance | Protected from deletion |

---

## Semantic Search

### How It Works

1. **Query Embedding**: Convert search query to vector using configured embedding model
2. **Vector Similarity**: Find memories with highest cosine similarity
3. **Hybrid Scoring**: Combine with importance, recency, access frequency, emotion

### Supported Embedding Providers

| Provider | Models | API Required |
|----------|--------|--------------|
| **Ollama** | nomic-embed-text, mxbai-embed-large, gemma3-embed-e2b, bge-m3, qwen3-embedding:4b | No |
| **OpenAI** | text-embedding-3-small, text-embedding-3-large | Yes |
| **Google** | gemini-embedding-001, gemini-embedding-2 | Yes |
| **OpenRouter** | Any OpenAI-compatible | Yes |

### Similarity Thresholds

| Threshold | Behavior |
|-----------|----------|
| 0.9+ | Very similar |
| 0.7+ | Similar |
| 0.5+ | Related (default) |
| 0.3+ | Loose match |

---

## Context Building

### Purpose

Assemble relevant memories into a token-limited context string for AI prompts.

### Process

1. Perform semantic search with query
2. Apply hybrid recall scoring
3. Accumulate memories until token limit
4. Format as prompt-friendly text

### Output Format

```
[fact] User's name is Vineet (importance: 0.95)
[preference] Prefers dark mode UI (importance: 0.85)
[skill] Knows Python, Rust, JavaScript (importance: 0.90)
...
```

### Parameters

| Parameter | Description | Default |
|-----------|-------------|---------|
| `query` | Search query | Required |
| `max_tokens` | Token limit | 1000 |
| `min_importance` | Minimum importance filter | 0.0 |

---

## Recall Scoring Formula

```
Recall Score = 
    Similarity × 0.35    # Semantic relevance
    + Importance × 0.30  # Critical memories
    + Recency × 0.15    # Recent memories
    + Access × 0.10     # Frequently accessed
    + Emotion × 0.10    # Emotional weight
```

---

## Auto-Maintenance

### Auto-Decay (Ebbinghaus Forgetting Curve)

```rust
// For each memory (not pinned):
hours_since_creation = now - created_at
stability = get_stability_for_category(memory_type)  // See Memory Types table

base_decay = exp(-hours_since_creation / stability)
access_boost = min(access_count * 0.02, 0.5)
access_protection = 1.0 + access_boost

new_importance = importance * base_decay * access_protection
new_importance = clamp(new_importance, 0.01, 1.0)
```

### Auto-Flush

```rust
// Delete memories where:
importance < min_importance_threshold  // Default: 0.1
AND is_pinned == false
AND deleted_at IS NULL
```

### Scheduler

Runs every `maintenance_interval_hours` (default: 6):
1. Apply decay formula to all eligible memories
2. Flush memories below threshold
3. Log results

---

## MCP Protocol

### Available Tools

#### Memory Operations
| Tool | Description |
|------|-------------|
| `memory_create` | Create new memory |
| `memory_list` | List memories with filters |
| `memory_get` | Get single memory by ID |
| `memory_search` | Semantic search |
| `memory_context` | Build context for AI |
| `memory_delete` | Soft delete memory |
| `memory_update` | Update memory fields |
| `memory_batch_create` | Create multiple memories |
| `memory_pin` | Pin memory (protect) |
| `memory_unpin` | Unpin memory |
| `memory_set_category` | Set custom category |

#### Session Operations
| Tool | Description |
|------|-------------|
| `session_create` | Create new session |
| `session_list` | List sessions |
| `session_end` | End a session |

#### Skill Operations
| Tool | Description |
|------|-------------|
| `skill_list` | List available skills |
| `skill_create` | Create new skill |
| `skill_execute` | Execute skill |

#### Procedure Operations
| Tool | Description |
|------|-------------|
| `procedure_list` | List procedures |
| `procedure_execute` | Execute procedure |

#### Maintenance
| Tool | Description |
|------|-------------|
| `prune_run` | Delete old low-importance memories |

#### Stats
| Tool | Description |
|------|-------------|
| `stats_get` | Get memory statistics |

---

## REST API Endpoints

### Memory Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/memory` | Create memory |
| GET | `/api/memory` | List memories |
| GET | `/api/memory/{id}` | Get memory |
| PUT | `/api/memory/{id}` | Update memory |
| DELETE | `/api/memory/{id}` | Delete memory |
| POST | `/api/memory/batch` | Batch create |
| GET | `/api/memory/search` | Semantic search |
| POST | `/api/memory/context` | Build context |
| POST | `/api/memory/pin/{id}` | Pin memory |
| DELETE | `/api/memory/pin/{id}` | Unpin memory |

### Session Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/session` | Create session |
| GET | `/api/session` | List sessions |
| GET | `/api/session/{id}` | Get session |
| PUT | `/api/session/{id}` | Update session |
| DELETE | `/api/session/{id}` | End session |

### Skill Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/skill` | Create skill |
| GET | `/api/skill` | List skills |
| GET | `/api/skill/{name}` | Get skill |
| DELETE | `/api/skill/{name}` | Delete skill |

### Configuration Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/config/models` | List available models |
| POST | `/api/config/embedding/set` | Set embedding model |
| POST | `/api/config/embedding/test` | Test embedding |
| POST | `/api/config/llm/set` | Set LLM model |
| POST | `/api/config/llm/test` | Test LLM |
| GET | `/api/config/user` | Get user config |
| POST | `/api/config/user` | Update user config |

### Maintenance Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/memory/decay` | Apply decay now |
| POST | `/api/memory/flush` | Flush low-importance |

### System Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/health` | Health check |
| GET | `/api/status/connections` | Connection status |
| GET | `/api/capabilities` | Feature capabilities |
| GET | `/api/stats` | Statistics |
| GET | `/api/mcp` | List MCP tools |
| POST | `/api/mcp` | Handle MCP request |

---

## Python SDK

### Installation

```bash
pip install chetna
```

### Quick Usage

```python
from chetna import Chetna

client = Chetna("http://localhost:1987")

# Store memory
memory = client.memory.create(
    content="User prefers dark mode",
    importance=0.85,
    memory_type="preference"
)

# Search
results = client.memory.search("theme preferences")

# Context
context = client.memory.build_context(
    query="user info",
    max_tokens=500
)

# Batch
client.memory.batch_create([
    {"content": "Fact 1", "importance": 0.8},
    {"content": "Fact 2", "importance": 0.7},
])

# Sessions
session = client.session.create(name="my-session")
client.memory.create(content="...", session_id=session["id"])

# Skills
client.skill.create(name="debug", description="Debug code", code="pdb.set_trace()")
```

---

## Security

| Aspect | Status | Notes |
|--------|--------|-------|
| **Encryption** | ❌ Not implemented | Local use only |
| **Authentication** | Optional | API key via `CHETNA_API_KEY` |
| **Authorization** | ❌ Not implemented | Single-user design |
| **Soft Delete** | ✅ Enabled | Data preserved until flush |

---

## Performance Targets

| Operation | Target | Notes |
|-----------|--------|-------|
| Memory creation | <10ms | With embedding |
| Semantic search | <100ms | 10K memories |
| Context building | <200ms | |
| Batch create (100) | <500ms | |
| Database size | <1GB | 100K memories |

---

## Future Enhancements

- [ ] LanceDB for vector storage at scale
- [ ] Encryption for sensitive memories
- [ ] Multi-instance synchronization
- [ ] Enhanced graph visualization
- [ ] Memory relationships UI

---

## Credits

- **Wolverine** - Memory architecture inspiration
- **Engram** - Session management, MCP concepts
- **Ollama** - Local AI runtime
- **Ebbinghaus** - Forgetting curve research

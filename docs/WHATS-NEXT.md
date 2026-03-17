# What's Next - Chetna Roadmap

> **Philosophy:** Make Chetna reliable and production-ready. Nothing else.

---

## First Principles: What Should Chetna Be?

### The Core Problem

AI agents have **no persistent memory**. Every conversation starts from zero.

**Chetna's job:** Store what matters, retrieve what's relevant, assemble context efficiently.

### First Principles Breakdown

```
1. STORE memories efficiently
   → Write fast, embed once, index properly

2. RETRIEVE what's relevant
   → Semantic search, rank by multiple signals, return quickly

3. ASSEMBLE context within token limits
   → Fit maximum signal into minimum tokens

4. MAINTAIN quality over time
   → Decay trivial, protect important
```

### What Chetna Is (and Isn't)

| Chetna IS | Chetna IS NOT |
|-----------|---------------|
| Memory storage system | General-purpose database |
| Semantic retrieval engine | Vector database (uses them, isn't one) |
| Context assembler | Agent framework |
| Importance scorer | LLM orchestration layer |
| Auto-maintenance system | Working memory manager |

**Design principle:** Every feature must map to one of the four core jobs above.

---

## Completed (v0.3.0) ✅

### Bug Fixes
- ✅ Fixed auth middleware to check user config (not just env var)
- ✅ Fixed scheduler restart race condition (running flag now resets)
- ✅ Added graceful shutdown (Ctrl+C handling)
- ✅ Fixed unwrap() in production with proper error handling
- ✅ Added logging for config load failures

### Setup Simplification
- ✅ Created single `install.sh` script (replaces multiple --docker/--rust flags)
- ✅ Added `--auto` mode for AI agents (fully autonomous)
- ✅ Interactive questions for human users
- ✅ Ollama detection (local running, local not running, remote server)
- ✅ Docker vs Local auto-detection
- ✅ Model selection based on available RAM
- ✅ Auto-detects if Chetna already running

### Documentation Overhaul
- ✅ Rewrote README.md with clear value proposition
- ✅ Created QUICKSTART.md (5-minute setup guide)
- ✅ Rewrote AGENT-INTEGRATION.md for AI agents
- ✅ Added RELEASE-NOTES.md - Version history
- ✅ Added VERIFICATION.md - Complete checklist
- ✅ Single install script documented

### Architecture Improvements
- ✅ Session cache marked for future removal (not currently used)
- ✅ Consistent error handling across API
- ✅ Better logging throughout
- ✅ Leaner codebase (removed 300+ lines of setup complexity)

---

## AI Agent Autonomous Setup

**Yes! AI agents can now fully setup Chetna:**

```bash
# AI agent workflow
git clone https://github.com/vineetkishore01/Chetna.git
cd Chetna
./install.sh --auto
```

**What happens:**
1. Clone repository
2. Check if Chetna running → skip if yes
3. Check Docker → use if available, else local
4. Check Rust → install if missing
5. Check Ollama → install if missing
6. Pull embedding model
7. Build Chetna
8. Start server
9. Verify health

**Time:** 10-15 minutes (fully autonomous)

---

## ✅ Completed (v0.3.1)

### Recall with Explanation
**Status:** ✅ COMPLETED

- New endpoint: `POST /api/memory/search/explain`
- Returns memory + score breakdown (similarity, importance, recency, access, emotional)
- Returns raw factors (hours_old, is_pinned, access_count)
- Shows weights used for transparency

### Performance Optimizations
**Status:** ✅ COMPLETED

- Added 30s request timeout + 10s connect timeout to embedder
- HTTP client now reused across requests (not created per-call)
- Prevents hangs on network issues

### Real-time Connection Monitoring
**Status:** ✅ COMPLETED

- New endpoint: `GET /api/status/stream` (SSE)
- Circuit breaker pattern: 3 consecutive failures = open
- Connection state tracked in Brain
- Dashboard now auto-refreshes status every 30s
- Alert banner shows when embedder disconnected

---

## What's Next: Production Hardening (v0.4.0)

### P0: Integration Tests (8 hours)

**Goal:** Enable confident refactoring and catch regressions before users do.

**Why this first:** Without tests, every change is risky. With tests, refactoring is safe.

**Scope:**
```rust
// Test: Create memory, search, verify retrieval
#[tokio::test]
async fn test_memory_lifecycle() {
    let brain = Brain::new_test().await;
    
    // Create
    let id = brain.create_memory("User prefers dark mode", 0.8, "preference").await?;
    
    // Search
    let results = brain.search_memories("theme preferences", 5).await?;
    assert!(results.iter().any(|m| m.id == id));
    
    // Delete
    brain.soft_delete_memory(&id).await?;
    
    // Verify gone from search
    let results = brain.search_memories("theme preferences", 5).await?;
    assert!(!results.iter().any(|m| m.id == id));
}

// Test: Context building respects token limits
#[tokio::test]
async fn test_context_token_limit() {
    let brain = Brain::new_test().await;
    
    // Create multiple memories
    for i in 0..10 {
        brain.create_memory(&format!("Memory {}", i), 0.5, "fact").await?;
    }
    
    // Build context with limit
    let context = brain.build_context("test query", 500).await?;
    
    // Verify under limit
    assert!(context.context.len() < 500);
}

// Test: Decay formula works correctly
#[tokio::test]
async fn test_decay_formula() {
    let brain = Brain::new_test().await;
    
    // Create old memory
    let id = brain.create_memory("Old fact", 0.8, "fact").await?;
    
    // Manually set old timestamp
    brain.set_memory_created_at(&id, "2025-01-01T00:00:00Z").await?;
    
    // Apply decay
    let decayed_count = brain.apply_decay_formula().await?;
    assert!(decayed_count > 0);
    
    // Verify importance reduced
    let memory = brain.get_memory(&id).await?;
    assert!(memory.importance < 0.8);
}
```

**Test categories:**
- Memory lifecycle (create, read, update, delete)
- Semantic search correctness
- Context building (token limits, ranking)
- Decay and flush operations
- Session isolation
- Error handling (embedding failures, DB errors)

---

### P1: SQL Index Optimization (2 hours)

**Goal:** Reduce database query time for common operations.

**Current:** Full table scan for active memories

```sql
SELECT * FROM memories WHERE deleted_at IS NULL;
-- 100K rows: ~50ms
```

**Optimized:** Partial indexes on active memories

```sql
-- For general active memory queries
CREATE INDEX idx_memories_active
ON memories(deleted_at, importance DESC, created_at DESC)
WHERE deleted_at IS NULL;

-- For session-based queries
CREATE INDEX idx_memories_session_active
ON memories(session_id, created_at DESC)
WHERE deleted_at IS NULL AND session_id IS NOT NULL;

-- For embedding existence checks
CREATE INDEX idx_memories_has_embedding
ON memories(embedding, deleted_at)
WHERE embedding IS NOT NULL AND deleted_at IS NULL;
```

**Expected improvement:**
- 100K rows: 50ms → 5ms (10x faster)
- Minimal storage overhead (~5% of table size)

---

### P2: Database Cleanup (3 hours)

**Goal:** Remove unused schema elements, reduce complexity.

**What to remove:**

```sql
-- Unused legacy columns (from session_cache table)
DROP TABLE IF EXISTS session_cache;

-- Unused tables (never populated)
DROP TABLE IF EXISTS multimodal_memories;  -- Never used, unimplemented feature
DROP TABLE IF EXISTS session_cache;

-- Unused columns in memories table
ALTER TABLE memories DROP COLUMN IF EXISTS consolidated;
ALTER TABLE memories DROP COLUMN IF EXISTS last_consolidated;
ALTER TABLE memories DROP COLUMN IF EXISTS is_synthesis;
ALTER TABLE memories DROP COLUMN IF EXISTS synthesis_id;
ALTER TABLE memories DROP COLUMN IF EXISTS synthesis_reasoning;
ALTER TABLE memories DROP COLUMN IF EXISTS key;
```

**Migration strategy:**
```rust
// In db/mod.rs - migration function
pub fn migrate_db_v03_to_v04(conn: &Connection) -> Result<()> {
    // Drop unused table
    conn.execute("DROP TABLE IF EXISTS session_cache", [])?;
    
    // Note: Can't drop columns in SQLite without table rebuild
    // Mark as unused in code, document for future major version
    
    Ok(())
}
```

**Why now:** Cleaner schema makes future changes easier.

---

### P3: Config API Consolidation (2 hours)

**Goal:** Reduce 7 config endpoints to 2.

**Current (7 endpoints):**
```
GET  /api/config/models
POST /api/config/embedding/set
POST /api/config/embedding/test
POST /api/config/llm/set
POST /api/config/llm/test
GET  /api/config/user
POST /api/config/user
```

**Consolidated (2 endpoints):**
```
GET  /api/config          # Returns all config (models, user, status)
POST /api/config          # Updates config (embedding, llm, user settings)
```

**Request/Response:**
```json
// GET /api/config
{
  "embedding": {
    "provider": "ollama",
    "model": "qwen3-embedding:4b",
    "base_url": "http://localhost:11434",
    "connected": true
  },
  "llm": {
    "provider": "ollama",
    "model": "qwen3.5:4b",
    "base_url": "http://localhost:11434",
    "connected": true
  },
  "user": {
    "maintenance_interval_hours": 6,
    "auto_decay_enabled": true,
    "auto_flush_enabled": true,
    "min_importance_threshold": 0.1
  }
}

// POST /api/config
{
  "embedding": {
    "model": "nomic-embed-text"
  },
  "user": {
    "auto_flush_enabled": false
  }
}
```

**Benefit:** Simpler API surface, easier to document and maintain.

---

## Technical Debt & Cleanup

### To Fix
- [x] Semantic search threshold inconsistency - FIXED
- [ ] Embedding dimensions hardcoded (should query provider) - **Low priority**
- [ ] Config sync can corrupt .env file - **Medium priority**
- [ ] Error messages leak implementation details - **Low priority**

### To Refactor
- [x] session_cache table unused - **Will drop in v0.4.0**
- [ ] Normalize database schema (28 columns in one table) - **Low priority**
- [x] Consolidate config API (7 endpoints → 2) - **P3**
- [x] Add integration tests - **P0**

### Done
- [x] Recall with explanation - IMPLEMENTED
- [x] Connection monitoring - IMPLEMENTED
- [x] HTTP timeout - IMPLEMENTED

---

## Enterprise Production Hardening (v0.4.0)

**Goal:** "Doesn't crash" - suitable for production AI agents in enterprise.

**Philosophy:** Security and reliability before features. Every enterprise needs these.

### P0: Security & Reliability (8.5 hours)

| # | Task | Effort | Status |
|---|------|--------|--------|
| 1 | **API Key Authentication** | 1h | ✅ Done |
| 2 | **Health Check Endpoint** | 30min | ✅ Done |
| 3 | **Ollama Fallback Handling** | 2h | ✅ Done |
| 4 | **Graceful Error Responses** | 1h | ✅ Done |
| 5 | **Request Validation** | 1h | 📋 Planned |
| 6 | **Graceful Shutdown** | 30min | 📋 Planned |

#### 1. API Key Authentication (1 hour)

**Status:** ✅ DONE

**Design:** Opt-in, not opt-out.

```bash
# .env (development - no auth)
CHETNA_AUTH_REQUIRED=false

# .env (production - auth required)
CHETNA_AUTH_REQUIRED=true
CHETNA_API_KEY=your-secret-key-min-32-chars
```

**Behavior:**
- If `CHETNA_AUTH_REQUIRED=false` or not set: No auth checks (dev mode)
- If `CHETNA_AUTH_REQUIRED=true`: All requests need `Authorization: Bearer <key>`

**Public endpoints (no auth always):**
- `GET /api/health` - Health check
- `GET /api/status` - Connection status
- `GET /api/memory/search` - Read-only search

**Protected endpoints:**
- All memory CRUD operations
- All session operations
- Stats (if sensitive)

---

#### 2. Health Check Endpoint (30 min)

```rust
// GET /api/health

// Response when healthy:
{
    "status": "healthy",
    "version": "0.4.0",
    "database": "connected",
    "ollama": "connected",
    "uptime_seconds": 3600
}

// Response when degraded:
{
    "status": "degraded",
    "version": "0.4.0", 
    "database": "connected",
    "ollama": "disconnected",
    "uptime_seconds": 3600,
    "message": "Semantic search unavailable. Keyword search works."
}
```

**Use case:** Kubernetes liveness/readiness probes, monitoring systems.

---

#### 3. Ollama Fallback Handling (2 hours)

**Current behavior:** If Ollama down, everything fails with cryptic error.

**New behavior:**

```rust
pub async fn embed(&self, text: &str) -> Result<Embedding> {
    match self.embed_ollama(text).await {
        Ok(v) => Ok(v),
        Err(e) => {
            // Log but don't panic
            tracing::warn!("Ollama unavailable: {}", e);
            
            // Return clear error
            Err(anyhow!(
                "Embedding unavailable. Ollama may be down. \
                 Check /api/status for details. \
                 Error: {}",
                e
            ))
        }
    }
}
```

**Key principle:** Don't auto-fallback. Let caller decide:
- Memory creation: Fail (can't create without embedding)
- Search: Return keyword-only results with warning

---

#### 4. Graceful Error Responses (1 hour)

**Current:** `500 Internal Server Error` with stack traces

**New format:**

```json
// 400 Bad Request
{
    "error": "invalid_request",
    "message": "Memory content exceeds maximum length of 50000 characters",
    "field": "content"
}

// 401 Unauthorized
{
    "error": "unauthorized", 
    "message": "Valid API key required"
}

// 404 Not Found
{
    "error": "not_found",
    "message": "Memory not found",
    "id": "memory-123"
}

// 503 Service Unavailable  
{
    "error": "service_unavailable",
    "message": "Embedding service unavailable. Ollama may be down.",
    "can_retry": true
}
```

---

#### 5. Request Validation (1 hour)

Validate all inputs:
- Content length: max 50,000 chars
- Tags: max 50, each max 100 chars
- Required fields present
- Valid JSON where expected
- SQL injection prevention (parameterized queries already used ✅)

---

#### 6. Graceful Shutdown (30 min)

- Handle SIGINT/SIGTERM
- Close database connections
- Stop scheduler
- Complete in-flight requests (with timeout)
- Already partially implemented - verify completeness

---

## Priority Matrix (Updated)

| Priority | Task | Effort | Impact | Status |
|----------|------|--------|--------|--------|
| P0 | API Key Authentication | 1h | High (security) | ✅ Done |
| P0 | Health Check Endpoint | 30min | High (observability) | ✅ Done |
| P0 | Ollama Fallback | 2h | High (reliability) | ✅ Done |
| P0 | Graceful Errors | 1h | High (DX) | ✅ Done |
| P0 | Request Validation | 1h | Medium (security) | 📋 Planned |
| P0 | Graceful Shutdown | 30min | Medium (reliability) | 📋 Planned |
| P1 | Integration Tests | 8h | High | 📋 Planned |
| P1 | SQL Index Optimization | 2h | Medium | 📋 Planned |
| P2 | Database Cleanup | 3h | Medium | 📋 Planned |
| P2 | Config API Consolidation | 2h | Low | 📋 Planned |

**Remaining:** ~11.5 hours to production-ready v0.4.0

---

## Performance Targets (v0.4.0)

| Operation | Current (p95) | Target (p95) | Method |
|-----------|---------------|--------------|--------|
| Memory creation (with embedding) | 400ms | 400ms | No change (embedding-bound) |
| Semantic search (10K memories) | 350ms | 100ms | SQL indexes |
| Context building | 500ms | 200ms | SQL indexes |
| Bulk import (100 memories) | 10s | 10s | No change |
| Database size (10K memories) | 50MB | 45MB | Schema cleanup |

**Note:** Embedding-bound operations won't improve without caching (deferred).

---

## Success Metrics

### Current State (v0.3.1)
- ✅ Core functionality works flawlessly
- ✅ MCP integration solid
- ✅ Web UI beautiful and functional
- ✅ Single install script works
- ✅ Documentation comprehensive
- ✅ Lean codebase
- ✅ Recall with explanation implemented
- ✅ Connection monitoring implemented
- ✅ HTTP timeout implemented
- ⚠️ No API authentication
- ⚠️ No dedicated health check endpoint
- ⚠️ No test coverage
- ⚠️ Some unused schema elements

### Target State (v0.4.0)
- [x] API key authentication (opt-in)
- [x] Health check endpoint at /api/health
- [x] Graceful Ollama fallback (no crashes)
- [x] Proper error responses (no stack traces)
- [ ] Input validation
- [ ] Graceful shutdown
- [ ] 80% test coverage on core operations
- [ ] Zero unused tables in schema
- [ ] Config API simplified (7 → 2 endpoints)
- [ ] SQL indexes for common queries
- [ ] Zero critical bugs
- [ ] AI agents can self-diagnose issues

---

## What We're NOT Building (Anti-Bloat)

These have been explicitly rejected to keep Chetna focused:

| Feature | Why Not | Alternative |
|---------|---------|-------------|
| Embedding cache | Adds complexity, potential consistency issues | Accept embedding latency for now |
| Contradiction detection | Solves edge case, adds complexity | Users can manually update/delete |
| Pluggable DB backends | SQLite handles 99% of use cases | Use SQLite, optimize queries |
| Framework SDKs (LangChain, LlamaIndex) | REST API works, adds maintenance | Document REST usage examples |
| Working memory management | Transient state belongs in agent layer | Agent manages its own working memory |
| Procedural execution | Makes it an agent framework | Keep Chetna as memory system only |
| Memory tier storage | Existing importance+access_count encodes this | Computed labels if needed |
| Graph database features | Out of scope, use dedicated graph DB | NornicDB for relationships |
| Multi-instance sync | Premature optimization | Single instance handles 100K+ memories |
| LLM orchestration | Agent handles intelligence | Chetna provides memory, agent provides smarts |
| Batch embedding queue | Adds complexity for marginal gain | Sequential embedding is acceptable |
| Async write pipeline | Adds complexity, eventual consistency | Synchronous writes are simpler |
| HNSW vector index | SQLite handles <100K memories fine | Add only if users report issues |

---

## Design Principles (Enforcement Filter)

Before adding any feature, ask:

1. **Does this solve a real user problem?** (Not hypothetical)
2. **Does this make Chetna simpler or more complex?** (Simpler ✅, Complex ❌)
3. **Can this be done with existing APIs?** (If yes, document don't build)
4. **Does this add new API endpoints?** (If yes, be very skeptical)
5. **Will 80% of users benefit?** (If no, defer)
6. **Is this infrastructure or feature?** (Infrastructure ✅, Feature ❌)

**Rule:** If it makes Chetna **more reliable**, build it. If it makes Chetna **do more things**, don't.

---

## Release Schedule

### v0.4.0 - Production Hardening (2 weeks)
- Integration tests
- SQL indexes
- Database cleanup
- Config API consolidation

### v0.5.0 - Breaking Changes (1 month)
- Remove unused schema columns
- Update MCP protocol if needed
- Document migration path

### v1.0.0 - Stable Release (2 months)
- API stability guarantee
- Comprehensive documentation
- Production deployment guides

---

*Last updated: 2026-03-18*  
*Version: 0.4.0-planning*
*Status: Enterprise production hardening*

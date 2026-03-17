# What's Next - Chetna Roadmap

> **Philosophy:** Make Chetna faster, smarter, and more reliable. Not bigger.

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
   → Decay trivial, protect important, resolve conflicts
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

## Performance & Scalability: First Principles Analysis

### Current Bottlenecks

```
┌─────────────────────────────────────────────────────────────┐
│ Memory Creation Pipeline                                    │
├─────────────────────────────────────────────────────────────┤
│ HTTP request          → 5ms        ✅ Fast                  │
│ Input validation      → 2ms        ✅ Fast                  │
│ Embedding (Ollama)    → 50-300ms   ❌ SLOW (network-bound)  │
│ SQLite INSERT         → 5ms        ✅ Fast                  │
│ Total                 → 62-312ms   ⚠️ Embedding dominates   │
└─────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────┐
│ Semantic Search Pipeline                                    │
├─────────────────────────────────────────────────────────────┤
│ Query embedding       → 50-300ms   ❌ SLOW (network-bound)  │
│ Load memories (batch) → 20-50ms    ✅ Acceptable            │
│ Cosine similarity     → 5-15ms     ✅ Fast (Rust)           │
│ Recall scoring        → 3-5ms      ✅ Fast                  │
│ Sort & return         → 5ms        ✅ Fast                  │
│ Total                 → 83-375ms   ⚠️ Embedding dominates   │
└─────────────────────────────────────────────────────────────┘
```

**Root cause:** Embedding calls are synchronous and network-bound.

---

### Optimization Strategy: Layered Caching

```
┌─────────────────────────────────────────────────────────────┐
│ Embedding Cache Strategy                                    │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  Query: "user preferences"                                  │
│    ↓                                                        │
│  ┌─────────────────────────────────────────────────────┐   │
│  │ L1: In-Memory Cache (HashMap)                       │   │
│  │ Key: content hash → Vector<f32>                     │   │
│  │ Hit rate: ~40% for repeated queries                 │   │
│  │ Latency: <1ms                                       │   │
│  └─────────────────────────────────────────────────────┘   │
│    ↓ (miss)                                                 │
│  ┌─────────────────────────────────────────────────────┐   │
│  │ L2: SQLite Cache (embedding_cache table)            │   │
│  │ Key: content_hash + model → embedding blob          │   │
│  │ Hit rate: ~80% cumulative                           │   │
│  │ Latency: 5-10ms                                     │   │
│  └─────────────────────────────────────────────────────┘   │
│    ↓ (miss)                                                 │
│  ┌─────────────────────────────────────────────────────┐   │
│  │ L3: Ollama API Call                                 │   │
│  │ Latency: 50-300ms                                   │   │
│  │ Then cache in L2 + L1                               │   │
│  └─────────────────────────────────────────────────────┘   │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

**Expected improvement:**
- p50: 300ms → 50ms (6x faster)
- p95: 500ms → 100ms (5x faster)
- p99: 800ms → 200ms (4x faster)

---

### Optimization Strategy: Batch Embedding

```
Current (sequential):
  Memory 1 → Embedding → Wait 100ms → Store
  Memory 2 → Embedding → Wait 100ms → Store
  Memory 3 → Embedding → Wait 100ms → Store
  Total: 300ms for 3 memories

Optimized (batch):
  [Memory 1, 2, 3] → Single API call → Wait 150ms → Store all
  Total: 150ms for 3 memories (2x faster)
```

**Implementation:**
```rust
// Batch embedding queue
struct EmbeddingQueue {
    queue: Vec<(String, Sender<EmbeddingResult>)>,
    batch_size: usize,
    flush_interval: Duration,
}

// Flush every 100ms or 10 items
async fn flush_batch(&mut self) {
    let texts: Vec<&str> = self.queue.iter()
        .map(|(text, _)| text.as_str())
        .collect();
    
    let embeddings = self.embedder.embed_batch(texts).await?;
    
    // Send results back to waiters
    for (embedding, (_, sender)) in embeddings.into_iter().zip(self.queue.drain(..)) {
        sender.send(Ok(embedding)).ok();
    }
}
```

---

### Optimization Strategy: Vector Index (HNSW)

**Current:** Linear scan with cosine similarity
```rust
// O(n) - scans all memories
for memory in all_memories {
    let similarity = cosine_similarity(query_vec, memory.embedding);
    // ...
}
```

**Problem:** Doesn't scale past 100K memories

**Solution:** HNSW (Hierarchical Navigable Small World) index

```
┌─────────────────────────────────────────────────────────────┐
│ HNSW Index Structure                                        │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│ Layer 3:    o-------o-------o          (sparse, long-range) │
│            /         \       \                              │
│ Layer 2:  o---o---o---o---o---o        (medium range)       │
│          / \ / \ / \ / \ / \ / \                            │
│ Layer 1: o-o-o-o-o-o-o-o-o-o-o-o       (dense, local)       │
│                                                             │
│ Search: O(log n) instead of O(n)                           │
│ 100K memories: 100,000 ops → ~17 ops                       │
└─────────────────────────────────────────────────────────────┘
```

**Options:**

| Option | Pros | Cons | Recommendation |
|--------|------|------|----------------|
| **Keep SQLite + linear scan** | Simple, no dependencies | Doesn't scale past 100K | ✅ For now (<10K memories typical) |
| **Add hnswlib Rust crate** | Fast, proven library | New dependency, FFI overhead | ⚠️ Consider at 50K+ memories |
| **Use LanceDB/Qdrant** | Production-scale | Major architecture change | ❌ Overkill for Chetna's scope |

**Decision:** Add embedding cache first. Add HNSW only when users report slowdowns with 50K+ memories.

---

### Optimization Strategy: Query Optimization

**Current:** Load all embeddings, then filter

```rust
// Inefficient: loads deleted memories too
let memories = sql.query("SELECT * FROM memories WHERE embedding IS NOT NULL")?;
let scored = memories.iter()
    .filter(|m| !m.deleted_at.is_some())  // Filter after load
    // ...
```

**Optimized:** Filter in SQL, load only what's needed

```rust
// Efficient: filter in SQL, only load non-deleted
let memories = sql.query(
    "SELECT id, content, embedding, importance, created_at 
     FROM memories 
     WHERE embedding IS NOT NULL 
       AND deleted_at IS NULL
     ORDER BY importance DESC
     LIMIT 1000"  // Early limit
)?;
```

**Additional SQL optimizations:**

```sql
-- Add index for common query pattern
CREATE INDEX IF NOT EXISTS idx_memories_active 
ON memories(deleted_at, embedding) 
WHERE deleted_at IS NULL;

-- Add index for importance-based ordering
CREATE INDEX IF NOT EXISTS idx_memories_importance 
ON memories(importance DESC, created_at DESC);

-- Add index for session-based queries
CREATE INDEX IF NOT EXISTS idx_memories_session 
ON memories(session_id, deleted_at) 
WHERE deleted_at IS NULL;
```

---

### Optimization Strategy: Async Pipeline

**Current:** Synchronous embedding calls block the entire request

```rust
// Current: blocks async runtime
pub async fn create_memory(&self, content: &str) -> Result<()> {
    let embedding = self.embedder.embed(content).await?;  // Blocks here
    // ...
}
```

**Optimized:** Offload embedding to background task

```rust
// Optimized: return immediately, embed in background
pub async fn create_memory(&self, content: &str) -> Result<MemoryId> {
    // Store immediately without embedding
    let id = self.store_memory_pending(content).await?;
    
    // Queue embedding for background processing
    self.embedding_queue.queue(id, content).await?;
    
    Ok(id)  // Return immediately (~10ms)
}

// Background task embeds and updates
async fn embedding_worker(queue: EmbeddingQueue, brain: Brain) {
    while let Some((id, content)) = queue.next().await {
        let embedding = embedder.embed(&content).await?;
        brain.update_embedding(id, embedding).await?;
    }
}
```

**Trade-off:** Memory isn't searchable semantically until embedding completes (~100ms later). Acceptable for write-heavy workloads.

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

## In Progress (v0.3.x) 🚧

### High-Value Features

#### 1. Contradiction Detection
**Status:** Design complete, implementation pending

**Problem:** Stale memories pollute AI context
- User says "I prefer dark mode" → stored
- Later says "Actually I love light mode now" → also stored
- AI has contradictory info, doesn't know which is current

**Solution:** Hybrid detection system
```
Flow:
1. User statement → Embedding created
2. Semantic search for similar memories (similarity > 0.85)
3. Heuristic check (150ms): Negation, temporal markers, sentiment flip
4. If medium confidence → LLM verification (3s)
5. Resolution: Archive old, link versions (supersedes/superseded_by)
```

**Estimated Effort:** 5 hours

**Why this isn't bloat:**
- ✅ Solves real user problem (stale facts)
- ✅ Uses existing infrastructure (embeddings + search)
- ✅ No new API surface (happens during `create_memory`)
- ✅ Makes Chetna **smarter**, not bigger

#### 2. LLM Re-Scoring Enhancement
**Status:** Basic version exists, enhancement pending

**Current:** Keyword heuristics (60% accuracy)
**Target:** LLM multi-dimensional scoring (90% accuracy)

**Enhancement:**
- Multi-dimensional: importance + valence + arousal + urgency + permanence
- Scheduled batch re-scoring (weekly, not per-request)
- Contradiction-aware scoring

**Estimated Effort:** 5 hours

**Why this isn't bloat:**
- ✅ Improves core functionality (memory quality)
- ✅ Batch processing (not per-request latency)
- ✅ Optional enhancement (graceful fallback)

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

## Performance Roadmap (v0.4.0)

### P0: Embedding Cache (8 hours)

**Goal:** Reduce p95 latency from 400ms to 100ms

```rust
// L1: In-memory cache
struct EmbeddingCache {
    cache: DashMap<String, Vec<f32>>,  // thread-safe HashMap
    hits: AtomicU64,
    misses: AtomicU64,
}

impl EmbeddingCache {
    async fn get_or_compute(&self, text: &str, embedder: &Embedder) -> Vec<f32> {
        let hash = self.hash(text);
        
        // L1: Check in-memory cache
        if let Some(embedding) = self.cache.get(&hash) {
            self.hits.fetch_add(1, Ordering::Relaxed);
            return embedding.clone();
        }
        
        // L2: Check SQLite cache
        if let Some(embedding) = self.load_from_sqlite(&hash).await? {
            self.cache.insert(hash, embedding.clone());
            self.hits.fetch_add(1, Ordering::Relaxed);
            return embedding;
        }
        
        // L3: Compute via Ollama
        self.misses.fetch_add(1, Ordering::Relaxed);
        let embedding = embedder.embed(text).await?;
        
        // Store in both caches
        self.cache.insert(hash.clone(), embedding.clone());
        self.save_to_sqlite(&hash, &embedding).await?;
        
        embedding
    }
}
```

**Expected metrics:**
- Cache hit rate: 60-80% for typical workloads
- p50 latency: 300ms → 50ms
- p95 latency: 500ms → 100ms
- p99 latency: 800ms → 200ms

---

### P1: Batch Embedding Queue (6 hours)

**Goal:** Improve throughput for bulk operations

```rust
// Batch queue with automatic flushing
struct EmbeddingQueue {
    queue: Arc<Mutex<Vec<PendingEmbedding>>>,
    batch_size: usize,        // Flush after N items
    flush_interval: Duration, // Or after T time
    notifier: broadcast::Sender<EmbeddingResult>,
}

struct PendingEmbedding {
    id: String,
    content: String,
    response: oneshot::Sender<Result<Vec<f32>>>,
}

impl EmbeddingQueue {
    async fn queue(&self, id: String, content: String) -> Result<Vec<f32>> {
        let (tx, rx) = oneshot::channel();
        
        self.queue.lock().await.push(PendingEmbedding {
            id,
            content,
            response: tx,
        });
        
        // Wait for result
        rx.await?
    }
    
    async fn worker_loop(&self) {
        loop {
            tokio::select! {
                _ = sleep(self.flush_interval) => {
                    self.flush_batch().await.ok();
                }
                _ = self.queue_notified.recv() => {
                    if self.queue.lock().await.len() >= self.batch_size {
                        self.flush_batch().await.ok();
                    }
                }
            }
        }
    }
}
```

**Expected metrics:**
- Bulk import (100 memories): 10s → 2s (5x faster)
- API throughput: 10 req/s → 50 req/s

---

### P2: SQL Index Optimization (2 hours)

**Goal:** Reduce database query time

```sql
-- Current: Full table scan for active memories
SELECT * FROM memories WHERE deleted_at IS NULL;

-- Optimized: Partial index on active memories
CREATE INDEX idx_memories_active 
ON memories(deleted_at, importance DESC, created_at DESC)
WHERE deleted_at IS NULL;

-- Query planner now uses index scan instead of table scan
-- 100K rows: 50ms → 5ms
```

**Additional indexes:**
```sql
-- For session-based queries
CREATE INDEX idx_memories_session_active
ON memories(session_id, deleted_at, created_at)
WHERE deleted_at IS NULL;

-- For embedding existence checks
CREATE INDEX idx_memories_embedding_exists
ON memories(embedding, deleted_at)
WHERE embedding IS NOT NULL AND deleted_at IS NULL;
```

---

### P3: Async Write Pipeline (4 hours)

**Goal:** Make writes non-blocking

```rust
// Current: Synchronous
pub async fn create_memory(&self, content: &str) -> Result<Memory> {
    let embedding = self.embed(content).await?;  // 100ms block
    self.insert(content, embedding).await?;       // 5ms
    // Total: 105ms
}

// Optimized: Asynchronous
pub async fn create_memory(&self, content: &str) -> Result<MemoryId> {
    let id = Uuid::new_v4().to_string();
    
    // Insert immediately without embedding
    self.insert_pending(&id, content).await?;  // 5ms
    
    // Queue embedding for background processing
    self.embedding_queue.queue(id.clone(), content).await?;
    
    Ok(id)  // Return in 5ms, embedding happens async
}
```

**Trade-offs:**
- ✅ Writes return in 5ms instead of 105ms
- ⚠️ Memory not semantically searchable for ~100ms
- ✅ Acceptable for most use cases

---

## Technical Debt & Cleanup

### To Fix
- [x] Semantic search threshold inconsistency - FIXED
- [ ] Embedding dimensions hardcoded (should query provider) - **Low priority**
- [ ] Config sync can corrupt .env file - **Medium priority**
- [ ] Error messages leak implementation details - **Low priority**

### To Refactor
- [x] session_cache table unused - **Will clean in v0.5.0 (breaking)**
- [ ] Normalize database schema (28 columns → split into logical tables) - **Low priority**
- [ ] Consolidate config API (7 endpoints → 2) - **Low priority**
- [ ] Add integration tests - **High priority**

### Done
- [x] Recall with explanation - IMPLEMENTED
- [x] Connection monitoring - IMPLEMENTED
- [x] HTTP timeout - IMPLEMENTED

---

## Priority Matrix

| Priority | Task | Effort | Impact | Status |
|----------|------|--------|--------|--------|
| P0 | Embedding Cache (L1+L2) | 8h | High (6x latency reduction) | 📋 Planned |
| P0 | Contradiction Detection | 5h | High (solves stale facts) | 📋 Planned |
| P1 | Batch Embedding Queue | 6h | Medium (5x throughput) | 📋 Planned |
| P1 | Integration Tests | 8h | High (enables refactoring) | 📋 Planned |
| P2 | SQL Index Optimization | 2h | Medium (10x query speed) | 📋 Planned |
| P2 | Async Write Pipeline | 4h | Medium (20x write speed) | 📋 Planned |
| P3 | Database normalization | 8h | Low (internal cleanup) | ⏳ Backlog |
| P3 | Config API consolidation | 2h | Low (internal cleanup) | ⏳ Backlog |

---

## Performance Targets (v0.4.0)

| Operation | Current (p95) | Target (p95) | Improvement |
|-----------|---------------|--------------|-------------|
| Memory creation (with embedding) | 400ms | 100ms | 4x faster |
| Semantic search (10K memories) | 350ms | 100ms | 3.5x faster |
| Context building | 500ms | 200ms | 2.5x faster |
| Bulk import (100 memories) | 10s | 2s | 5x faster |
| Database size (10K memories) | 50MB | 40MB | 20% smaller |

---

## Success Metrics

### Current State (v0.3.1)
- ✅ Core functionality works flawlessly
- ✅ MCP integration solid
- ✅ Web UI beautiful and functional
- ✅ Single install script works
- ✅ Documentation comprehensive
- ✅ Lean codebase
- ⚠️ Latency acceptable but not optimal (p95 ~400ms)

### Target State (v0.4.0)
- [ ] Embedding cache implemented (60%+ hit rate)
- [ ] Batch embedding queue working
- [ ] p95 latency <100ms for cached queries
- [ ] p95 latency <200ms for uncached queries
- [ ] Contradiction detection working
- [ ] Zero critical bugs
- [ ] 80% test coverage
- [ ] AI agents can self-diagnose issues

---

## What We're NOT Building (Anti-Bloat)

These have been explicitly rejected to keep Chetna focused:

| Feature | Why Not | Alternative |
|---------|---------|-------------|
| Pluggable DB backends (PostgreSQL, etc.) | SQLite handles 99% of use cases | Use SQLite, optimize queries |
| Framework SDKs (LangChain, LlamaIndex) | REST API works, adds maintenance | Document REST usage examples |
| Working memory management | Transient state belongs in agent layer | Agent manages its own working memory |
| Procedural execution | Makes it an agent framework | Keep Chetna as memory system only |
| Memory tier storage (Anchor/Active/etc.) | Existing importance+access_count encodes this | Computed labels if needed |
| Graph database features | Out of scope, use dedicated graph DB | NornicDB for relationships |
| Multi-instance sync | Premature optimization | Single instance handles 100K+ memories |
| LLM orchestration | Agent handles intelligence | Chetna provides memory, agent provides smarts |

---

## Design Principles (Enforcement Filter)

Before adding any feature, ask:

1. **Does this solve a real user problem?** (Not hypothetical)
2. **Does this make Chetna smarter or bigger?** (Smarter ✅, Bigger ❌)
3. **Can this be done with existing APIs?** (If yes, document don't build)
4. **Does this add new API endpoints?** (If yes, be very skeptical)
5. **Will 80% of users benefit?** (If no, defer)
6. **Is this infrastructure or feature?** (Infrastructure ✅, Feature ❌)

**Rule:** If it makes Chetna **better at being Chetna**, build it. If it makes Chetna **something else**, don't.

---

*Last updated: 2026-03-18*  
*Version: 0.4.0-planning*

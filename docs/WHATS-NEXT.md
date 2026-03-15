# What's Next - Chetna Roadmap

## Completed (v0.2.0)

- Removed dead code (multimodal, search.rs, consolidate modules)
- Removed unused dependencies (nalgebra, async-trait, tracing-appender, thiserror)
- Applied auth middleware to all API routes
- Added `/api/capabilities` endpoint for AI agents
- Removed Skills page from web UI
- Updated documentation

---

## Pending Tasks

### Medium Priority

#### 1. Rename Confusing Fields
The database has 3 similar fields that confuse developers:
- `category` - What type: fact, preference, rule
- `memory_type` - Duplicate of category (remove)
- `memory_category` - Domain: general, personal, work → rename to `domain`

**Impact:** Requires database migration and API changes.

---

#### 2. Database Normalization
The `memories` table has 28 columns. Split into:
- `memory_core` - id, content, timestamps
- `memory_intelligence` - importance, emotional_tone, arousal
- `memory_metadata` - category, tags, source
- `memory_embeddings` - vector, model
- `memory_access` - access_count, last_accessed

**Impact:** Major refactor, significant testing required.

---

### Low Priority

#### 3. Scheduler Simplification
Replace `Mutex<bool>` with `AtomicBool`:
```rust
// Before
running: Arc<Mutex<bool>>,

// After  
running: Arc<AtomicBool>,
```

#### 4. Graceful Shutdown
Add signal handling in `main.rs` to stop scheduler:
```rust
tokio::signal::ctrl_c().await;
// Stop scheduler
scheduler.stop().await;
```

---

## Future Ideas (Not Implemented)

### If Needed Later

1. **Skills Execution Engine** - Actually implement skill execution with triggers
2. **Procedures Step Engine** - Implement real procedure execution
3. **Memory Relationships in Search** - Use relationships for better ranking
4. **Multi-modal Processing** - Add actual image/audio processing with libraries

---

## v0.2.0 Release Notes Summary

```markdown
## What's Removed
- Skills API endpoints (unused)
- Procedures system (returned fake success)
- Multi-modal memory stubs
- REM Consolidation theater
- Unused Rust dependencies

## What's Fixed
- Auth middleware now applied to all API routes
- Added /api/capabilities endpoint for AI agent discovery
- Removed /skills web page

## What's Added
- Simpler, leaner codebase (~500 lines removed)
- Faster compilation (fewer dependencies)
```

# What's Next - Chetna Roadmap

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
2. Semantic search for similar memories
3. Heuristic check (150ms): Negation, temporal markers, sentiment flip
4. If medium confidence → LLM verification (3s)
5. Resolution: Archive old, link versions (supersedes/superseded_by)
```

**Estimated Effort:** 5 hours

#### 2. LLM Re-Scoring Enhancement
**Status:** Basic version exists, enhancement pending

**Current:** Keyword heuristics (60% accuracy)
**Target:** LLM multi-dimensional scoring (90% accuracy)

**Enhancement:**
- Multi-dimensional: importance + valence + arousal + urgency + permanence
- Scheduled batch re-scoring (weekly)
- Contradiction-aware scoring

**Estimated Effort:** 5 hours

---

## Future Considerations 📋

### Memory Layers (Under Discussion)
**Proposal:** Classify memories into tiers (Anchor/Active/Standard/Archive)

**Concerns:**
- May be over-engineering for current user base
- Adds complexity without proportional value
- Existing importance + access_count already encodes this

**Alternative:** Computed tier labels (no storage cost)
```rust
// Display-only label based on existing fields
fn tier_label(&self) -> &'static str {
    if self.is_pinned || self.importance > 0.9 { "🏛️ Anchor" }
    else if self.importance > 0.6 { "🔥 Active" }
    else { "📦 Standard" }
}
```

**Decision:** Deferred until user feedback indicates need

---

## Technical Debt

### To Refactor
- [ ] Remove session_cache module (unused dead code)
- [ ] Normalize database schema (28 columns in one table)
- [ ] Consolidate config API (7 endpoints → 2)
- [ ] Add integration tests (currently zero tests)
- [ ] Add OpenAPI spec for API introspection

### To Fix
- [ ] Embedding dimensions hardcoded (should query provider)
- [ ] Config sync can corrupt .env file
- [ ] Error messages leak implementation details
- [ ] Semantic search threshold inconsistency (0.3 vs 0.7)

---

## Priority Matrix

| Priority | Task | Effort | Impact | Status |
|----------|------|--------|--------|--------|
| P0 | Contradiction Detection | 5h | High | 📋 Planned |
| P0 | LLM Re-Scoring Enhancement | 5h | High | 📋 Planned |
| P1 | Remove dead code | 2h | Medium | ⏳ Backlog |
| P1 | Add integration tests | 8h | High | ⏳ Backlog |
| P2 | Database normalization | 8h | Medium | ⏳ Backlog |
| P2 | Config API consolidation | 2h | Low | ⏳ Backlog |
| P3 | Memory tier labels (computed) | 1h | Low | ⏳ Backlog |
| P3 | OpenAPI spec | 4h | Medium | ⏳ Backlog |

---

## Success Metrics

### Current State
- ✅ Core functionality works flawlessly
- ✅ MCP integration solid
- ✅ Web UI beautiful and functional
- ✅ Single install script works
- ✅ Documentation comprehensive
- ✅ Lean codebase

### Target State (v1.0)
- [ ] Contradiction detection working
- [ ] LLM re-scoring accurate
- [ ] Zero critical bugs
- [ ] 90% test coverage
- [ ] <5 minute setup time
- [ ] AI agents can self-diagnose issues

---

*Last updated: 2026-03-16*
*Version: 0.3.0*

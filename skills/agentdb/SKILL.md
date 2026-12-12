---
name: agentdb
description: "AgentDB is RuvNet's standalone vector database package (npx agentdb, createAgentDBAdapter), not this estate's memory path. Use for 'set up AgentDB', AgentDB vector or RAG search, HNSW and quantisation tuning, QUIC sync, sharding, or its RL plugins. NOT for estate or project memory (RuVector memory_* tools; ruvector-catalog for RuVector components) or other vector DBs."
---

# AgentDB

AgentDB is a standalone RuvNet package, not this deployment's memory path. Durable agent and project memory here is RuVector-postgres via `mcp__claude-flow__memory_*` (bge-small-en-v1.5, 384-dim); for RuVector components use `ruvector-catalog`. See [references/khive-learnings.md §3](references/khive-learnings.md) for the detailed comparison.

Architecture, benchmarks and common API patterns: [AgentDB Overview](./docs/agentdb-overview.md).

## When to use

- **Vector search and RAG** — semantic/similarity search, RAG pipelines, quantisation, HNSW tuning, caching, batch operations, MCP integration with local AgentDB.
- **Memory patterns** — session memory, long-term storage, pattern learning, hierarchical memory, consolidation, ReasoningBank migration, when built on AgentDB.
- **Advanced deployments** — QUIC sync across hosts, multi-database or sharded setups, custom distance metrics, hybrid vector+metadata search, MMR diversity, context synthesis.
- **Reinforcement learning** — self-improving agents trained on logged experience (9 algorithms).

## When not to use

- Estate or project memory (storing, searching, retrieving facts) → the `memory_*` MCP tools; RuVector components → `ruvector-catalog`.
- Non-AgentDB vector stores (pgvector, Pinecone, Weaviate) and plain full-text search.
- Non-persistent, session-only state: ordinary in-memory data structures suffice.
- Unified development and quality workflows → `visioncraft`.

## Prerequisites

An OpenAI API key (for embeddings) or a custom embedding model — <!-- lint-ok: third-party/meta fact, not a RuVector claim --> this is AgentDB's own default requirement, not something this deployment's memory path needs. Distributed-systems basics help for QUIC sync.

## Quick path

```typescript
import { createAgentDBAdapter } from 'agentic-flow/reasoningbank';

// Distributed adapter with QUIC sync + hybrid retrieval
const adapter = await createAgentDBAdapter({
  dbPath: '.agentdb/distributed.db',
  enableQUICSync: true,
  syncPort: 4433,
  syncPeers: ['192.168.1.11:4433', '192.168.1.12:4433'],
});

const result = await adapter.retrieveWithReasoning(queryEmbedding, {
  metric: 'cosine',      // or 'euclidean' | 'dot'
  k: 20,
  useMMR: true,          // diverse results
  filters: { year: { $gte: 2023 } },  // hybrid metadata filter
});
```

## Reference tiers (load on demand)

| Topic | File |
|-------|------|
| CLI recipes: `init` (dimensions, presets, in-memory), `query` (top-k, thresholds, metrics, formats), import/export, `stats` | [references/cli-cookbook.md](./references/cli-cookbook.md) |
| TypeScript API: adapter setup, vector storage, similarity and hybrid search, RAG pipeline, batch operations, HNSW/caching/MMR notes, MCP server integration | [references/api-and-rag.md](./references/api-and-rag.md) |
| Performance tuning; fixes for slow search, high memory, poor relevance, wrong dimensions | [references/performance-and-troubleshooting.md](./references/performance-and-troubleshooting.md) |
| Memory patterns: session, long-term, pattern learning, hierarchical, consolidation, ReasoningBank migration (full code) | [references/pattern-examples.md](./references/pattern-examples.md) |
| KHIVE-informed v2 roadmap: orient dashboard, importance-weighted storage, entity graph, task DAG, tag retrieval, URI/URN addressing | [references/khive-v2-roadmap.md](./references/khive-v2-roadmap.md) · analysis: [references/khive-learnings.md](./references/khive-learnings.md) |
| QUIC synchronisation: enable, config, multi-node deploy, env vars, troubleshooting | [references/quic-sync.md](./references/quic-sync.md) |
| Search features: distance metrics, hybrid/weighted search, MMR, context synthesis | [references/search-features.md](./references/search-features.md) |
| Deployment: multi-database, sharding, connection pooling, error handling, CLI import/export/optimise | [references/deployment.md](./references/deployment.md) |
| Reinforcement-learning plugins: 9 algorithms, training API, decision-transformer config | [references/reinforcement-learning.md](./references/reinforcement-learning.md) |

## Quick troubleshooting

```bash
npx agentdb@latest stats ./agents.db                      # memory growing too large: check size, then quantise ('binary' 32x, 'scalar' 4x)
npx agentdb@latest migrate --source .swarm/memory.db      # migrate a legacy ReasoningBank with validation
```

Slow search: enable HNSW indexing and caching (see the performance reference).

## Learn more

- CLI help: `npx agentdb@latest --help`; per command: `npx agentdb@latest help <command>`
- [AgentDB Overview](./docs/agentdb-overview.md#links) for general links and [performance claims](./docs/agentdb-overview.md#performance-claims).

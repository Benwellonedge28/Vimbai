

# Batch 400 continuation checkpoint

Codex prepared this local unclaimed design under AGENTS.md sections 8 and 14. The exact verified Batch 399 baseline was continued after a fast-forward pull at `0801fdb6807c99f985a6a8ace878cf9de42345c6`.

| Primary source | Specification | Readiness |
|---|---|---|
| `rust/apps/store-move/src/lib.rs` | [Specification](../components/rust/apps/store-move/src/lib.rs.md) | D2 candidate |
| `rust/crates/adapters/database/src/lib.rs` | [Specification](../components/rust/crates/adapters/database/src/lib.rs.md) | D2 candidate |
| `rust/crates/platform/identity/src/lib.rs` | [Specification](../components/rust/crates/platform/identity/src/lib.rs.md) | D2 integration candidate |

The specification defines four byte-level commands, exact receipt hashing and atomic scoped replay precedence. A committed revoke is effective on the authoritative writer before an external acknowledgment can complete. Continuity comparison requires exact authenticated authority ancestry and reconciled Book receipt history before a shadow writer can be promoted.

Executed 7 canonical vectors with independent byte layouts and OpenSSL digest checks, 7 rejection vectors, and a disposable SQLite receipt specimen. Only the canonical v1 representation over validated intents is D4. Live publication, exact signed recovery proof, and runtime qualification remain D2. The repository was unchanged. No product runtime tests, preflight, freeze or PR.

Next work includes per-Book canonical checkpoint proof, verified rollback-safe authority persistence, and the actual hosted/local protected-route conformance design.

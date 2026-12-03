

# Batch 387 continuation checkpoint

## Source and scope

Fast-forward pull confirmed that Vimbai `main` remains at `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Root `AGENTS.md` section 14 governs the specifications. This checkpoint continues the exact verified Batch 386 ZIP. Each row below records source-specific review and the current design disposition.

| Source | Design | Readiness |
|---|---|---|
| `gateway/go/middleware/auth.go` | [Specification](../components/gateway/go/middleware/auth.go.md) | D2 candidate |
| `gateway/go/middleware/book_context.go` | [Specification](../components/gateway/go/middleware/book_context.go.md) | D2 candidate |
| `rust/apps/sync-server/src/main.rs` | [Specification](../components/rust/apps/sync-server/src/main.rs.md) | D2 candidate |
| `rust/apps/sync-server/src/surface.rs` | [Specification](../components/rust/apps/sync-server/src/surface.rs.md) | D2 candidate |
| `rust/crates/adapters/gateway/Cargo.toml` | [Specification](../components/rust/crates/adapters/gateway/Cargo.toml.md) | D2 candidate |
| `rust/crates/adapters/gateway/src/addresses.rs` | [Specification](../components/rust/crates/adapters/gateway/src/addresses.rs.md) | D4 implementation-ready, isolated route-table contract |
| `rust/crates/adapters/gateway/src/gateway.rs` | [Specification](../components/rust/crates/adapters/gateway/src/gateway.rs.md) | D2 candidate |
| `rust/crates/platform/access-control/abac/Cargo.toml` | [Specification](../components/rust/crates/platform/access-control/abac/Cargo.toml.md) | D2 candidate |
| `rust/crates/platform/access-control/abac/src/lib.rs` | [Specification](../components/rust/crates/platform/access-control/abac/src/lib.rs.md) | D2 candidate |
| `rust/crates/platform/access-control/abac/src/rule.rs` | [Specification](../components/rust/crates/platform/access-control/abac/src/rule.rs.md) | D2 candidate |
| `rust/crates/platform/access-control/abac/src/store.rs` | [Specification](../components/rust/crates/platform/access-control/abac/src/store.rs.md) | D2 candidate |
| `rust/crates/platform/access-control/abac/src/tests.rs` | [Specification](../components/rust/crates/platform/access-control/abac/src/tests.rs.md) | D2 candidate |
| `rust/crates/platform/access-control/rbac/Cargo.toml` | [Specification](../components/rust/crates/platform/access-control/rbac/Cargo.toml.md) | D2 candidate |
| `rust/crates/platform/access-control/rbac/src/lib.rs` | [Specification](../components/rust/crates/platform/access-control/rbac/src/lib.rs.md) | D2 candidate |
| `rust/crates/platform/access-control/rbac/src/permission.rs` | [Specification](../components/rust/crates/platform/access-control/rbac/src/permission.rs.md) | D4 implementation-ready, isolated parser and matcher |
| `rust/crates/platform/access-control/rbac/src/store.rs` | [Specification](../components/rust/crates/platform/access-control/rbac/src/store.rs.md) | D2 candidate |
| `rust/crates/platform/access-control/rbac/src/tests.rs` | [Specification](../components/rust/crates/platform/access-control/rbac/src/tests.rs.md) | D2 candidate |
| `rust/crates/platform/offline-sync/src/conflict.rs` | [Specification](../components/rust/crates/platform/offline-sync/src/conflict.rs.md) | D2 candidate |
| `rust/crates/platform/offline-sync/src/lib.rs` | [Specification](../components/rust/crates/platform/offline-sync/src/lib.rs.md) | D2 candidate |
| `rust/crates/platform/offline-sync/src/sync.rs` | [Specification](../components/rust/crates/platform/offline-sync/src/sync.rs.md) | D2 candidate |
| `rust/crates/platform/tenancy/Cargo.toml` | [Specification](../components/rust/crates/platform/tenancy/Cargo.toml.md) | D2 candidate |
| `rust/crates/platform/tenancy/src/access.rs` | [Specification](../components/rust/crates/platform/tenancy/src/access.rs.md) | D2 candidate |
| `rust/crates/platform/tenancy/src/lib.rs` | [Specification](../components/rust/crates/platform/tenancy/src/lib.rs.md) | D2 candidate |
| `rust/crates/platform/tenancy/src/organisation.rs` | [Specification](../components/rust/crates/platform/tenancy/src/organisation.rs.md) | D2 candidate |

## Authority decisions

| Decision | Accepted ADR-010 | Observed repository behavior | Evidence needed for cutover |
|---|---|---|---|
| ADR-010-MEMBERSHIP | Attached Books require organisation membership. Standalone Books use per-Book membership. | access::allows falls back to an active Book membership when organisation membership does not allow access. The domain page documents fallback. | Snapshot Book membership and organisation membership, calculate checked per-Book access deltas and preserve audit history. |
| ADR-010-DETACH | Detachment is outside the accepted membership model. | organisation::detach_book and API identity route exist. HTTP tests specify successful detachment under current behavior. | Inventory client and workflow use, then compare authorization before and after detachment. Preserve record identity and obtain explicit approval for changed access. |

ADR-010 supplies the accepted target while questions are pending. Record owner decisions as an accepted amendment or compatibility retirement plan before declaring affected paths ready. Keep tenancy, authentication, baseline permission, policy obligations and regulated ledger mutations in their owning layers.

## Dependency and evidence updates

Tenancy currently uses offline-sync for Book and standalone membership reads. Introducing a reverse dependency would create a cycle. The proposed provider-neutral view should be settled before moving old callers. RBAC's compatibility tests explicitly allow an assignment to an out-of-scope role. ABAC legacy tests assert permissive response fields for warnings and unfulfilled approvals. Preserve those as compatibility evidence and require strict decision types on protected routes.

The sync planner's running state must keep the latest revision of each key. A three-change contract test is specified. Empty push requests still need authorized scope resolution before any Book sequence is read. The proposed transaction binds every accepted entry and version, sequence, device watermark, audit evidence and receipt.

Two D4 contracts cover additive isolated work only. Downstream enforcement, migration and operational approval remain separately assessed. No runtime tests, Rust preflight, freeze or repository edits were performed. Static verification checked pinned source, route manifest structure, schema of the spec sections, continuation links, complete archive preservation, SHA-256 hashes and CRC.

## Continuation

- Close authority decisions and formalize a storage-neutral membership read boundary.
- Finish the offline-sync source ranges, Flutter queue, sync database and wire assurance consumers.
- Review the remaining storage adapters and suite semantics, then close actual provider acceptance requirements.
- Carry the results through the rest of the tracked component inventory in dependency order before opening a PR.

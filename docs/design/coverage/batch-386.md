

# Batch 386 continuation checkpoint

## Source authority and inspection

- Repository `Benwellonedge28/Vimbai`, branch `main`, commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. A full clone and fast-forward pull succeeded. Local HEAD, remote HEAD and Mukandara Repository Manager all reported the same commit as Batch 385. There is no main-branch revision delta from Batch 385.
- The commit has one tracked `AGENTS.md`, at the repository root. No `src/AGENTS.md` was present in the tree or in the available ref history. Section 14 of root `AGENTS.md` supplied the 18-part document structure.
- Git tree confirms 1,582 blobs and 443 directories. The inventory covers tracked paths. Source and dependency verification remain incremental.
- Open GitHub items inspected at discovery were pull requests #92 and #93 and issue #70. They concern dependencies. No design PR was created. Under the owner's instruction, keep drafting in the ZIP and defer the PR until the document programme is complete.
- The cumulative ZIP is a design overlay. Repository-owned material referenced by it, including accepted ADRs, belongs to the pinned checkout; archive verification is separate from repository integration.

## Delivered work

| Source component | Draft design path | Change |
|---|---|---|
| `rust/Cargo.lock` | [Specification](../../design/components/rust/Cargo.lock.md) | expanded |
| `rust/apps/api-server/src/identity.rs` | [Specification](../../design/components/rust/apps/api-server/src/identity.rs.md) | added |
| `rust/apps/api-server/src/tenancy_gate.rs` | [Specification](../../design/components/rust/apps/api-server/src/tenancy_gate.rs.md) | expanded |
| `rust/apps/local-runtime/src/main.rs` | [Specification](../../design/components/rust/apps/local-runtime/src/main.rs.md) | expanded |
| `rust/crates/adapters/database/src/lib.rs` | [Specification](../../design/components/rust/crates/adapters/database/src/lib.rs.md) | expanded |
| `rust/crates/adapters/database/src/postgres.rs` | [Specification](../../design/components/rust/crates/adapters/database/src/postgres.rs.md) | expanded |
| `rust/crates/adapters/database/src/sqlite.rs` | [Specification](../../design/components/rust/crates/adapters/database/src/sqlite.rs.md) | expanded |
| `rust/crates/adapters/database/tests/conformance/mod.rs` | [Specification](../../design/components/rust/crates/adapters/database/tests/conformance/mod.rs.md) | added |
| `rust/crates/adapters/wire/src/http.rs` | [Specification](../../design/components/rust/crates/adapters/wire/src/http.rs.md) | added |
| `rust/crates/adapters/wire/src/lib.rs` | [Specification](../../design/components/rust/crates/adapters/wire/src/lib.rs.md) | added |
| `rust/crates/domains/security/src/zero_trust.rs` | [Specification](../../design/components/rust/crates/domains/security/src/zero_trust.rs.md) | added |
| `rust/crates/platform/access-control/abac` | [Specification](../../design/components/rust/crates/platform/access-control/abac/DESIGN.md) | added |
| `rust/crates/platform/access-control/abac/src/decision.rs` | [Specification](../../design/components/rust/crates/platform/access-control/abac/src/decision.rs.md) | added |
| `rust/crates/platform/access-control/abac/src/operator.rs` | [Specification](../../design/components/rust/crates/platform/access-control/abac/src/operator.rs.md) | added |
| `rust/crates/platform/access-control/rbac` | [Specification](../../design/components/rust/crates/platform/access-control/rbac/DESIGN.md) | added |
| `rust/crates/platform/access-control/rbac/src/assignment.rs` | [Specification](../../design/components/rust/crates/platform/access-control/rbac/src/assignment.rs.md) | added |
| `rust/crates/platform/access-control/rbac/src/role.rs` | [Specification](../../design/components/rust/crates/platform/access-control/rbac/src/role.rs.md) | added |

## Important findings

- SQLite and PostgreSQL can disagree on line ordering and typed filters under their current implementations. SQLite ordinary create uses separate statements for the record and link. PostgreSQL limits idle storage in the pool without limiting active connections.
- The storage trait exposes compatibility methods that require further separation from privileged capabilities. Existing scope selectors are useful context, and prove no authorization by themselves.
- ADR-010 and the current fallback in tenancy disagree for Books owned by an organisation. Record the decision before cutover. Keep membership admission ahead of replay disclosure, and establish typed policy obligations independently of the legacy ABAC `allowed` flag.
- API identity durability and local bootstrap need the atomic storage, key and trust contracts defined in this group's proposals.

## Readiness and verification

All updated specifications remain **D2 candidates**. Scope, approved authorities and consumer integration are incomplete. Verification in this batch was static: checkout/remote comparison, tree/index correspondence, lock format/package/checksum syntax and edge resolution, and archive verification. Rust runtime tests and repo preflight did not run. Cargo and rustc were unavailable in the execution environment. No production conformance, D4, freeze or GitHub changes are claimed.

## Artifact history

Batch 385 verified as 106 entries and 399 numbered architecture headings. SHA-256, entry set, entry digests and CRC passed against both saved manifest copies. The current Batch 368 ZIP and both saved manifests match on all 71 entries. The Batch 369 report of six historical Batch 368 mismatch paths remains in `status.json`. Both retrieved Batch 384 manifests match all 106 entries of the available ZIP, including local-runtime main. Batch 385's report of a previous Batch 384 mismatch remains in the original Batch 385 manifest. No earlier bytes were recovered for either discrepancy. Keep all original versions and annotations. See [archive evidence](batch-386-archive-evidence.json) for observed digests and annotations.

## Continuation
1. Resolve ADR-010 membership precedence vs current organisation Book fallback before any protected-path cutover.
2. Finish separate storage file and Graph caller reviews, assign legacy record kind and relationship ownership, and finalize scoped operation and revision contracts.
3. Complete identity handler inventory, protected route and WebSocket coverage, both gateway boundaries and the sync server.
4. Complete per-file RBAC/ABAC, wire assurance and API consumer specifications and map approvals to approved workflow ownership.
5. Validate active dependency features/targets, external code and licenses, and run real-backend conformance and migration/failover testing.
6. Older archive copies that originally produced recorded mismatches remain unavailable in the evidence reviewed. Current saved artifact copies verify.

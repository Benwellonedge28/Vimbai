

# Batch 389 continuation checkpoint

Source remains `0801fdb6807c99f985a6a8ace878cf9de42345c6` after a fast-forward pull. Root AGENTS.md section 14 governs the component document supplements. This archive extends the verified Batch 388 ZIP and preserves both confirmed ADR-010 decisions.

## Delivered specifications

| Source | Design | Readiness |
|---|---|---|
| `apps/flutter/lib/features/organisations/data/organisation_service.dart` | [Specification](../../apps/flutter/lib/features/organisations/data/organisation_service.dart.md) | D2 candidate |
| `rust/apps/api-server/src/idempotency.rs` | [Specification](../../rust/apps/api-server/src/idempotency.rs.md) | D2 candidate |
| `rust/apps/api-server/src/records.rs` | [Specification](../../rust/apps/api-server/src/records.rs.md) | D2 candidate |
| `rust/crates/platform/offline-sync/src/sync.rs` | [Specification](../../rust/crates/platform/offline-sync/src/sync.rs.md) | D2 candidate |

- [Sync v2 protocol](../../docs/architecture/sync/protocol-v2.md) specifies scoped requests, exact sequences, fingerprint framing, receipt replay, indexed snapshot pagination and typed errors.
- [Sync provider contract](../../docs/architecture/sync/store-contract.md) specifies transactional write ordering, scoped indexes, receipt recovery and provider conformance.
- [Design fixtures](../../docs/architecture/sync/protocol-v2-vectors.json) include 15 exact codec cases and three fingerprint encodings. The sequence codec is D4. The end-to-end contract remains D2.

## Source findings that shape the implementation

- The API extracts a transport scope and a path Book through different inputs. V2 resolves one Book before protected work and compares any explicit selector with it.
- Legacy HTTP idempotency records claims and outcomes separately and wraps the tenancy-guarded records router. V2 requires protected admission and one authoritative receipt committed with the domain mutation.
- Invitations and wrapped-key metadata use separate writes in current offline-sync. Audit and core state changes also cross multiple calls. Generic metadata and key wraps share the same record kind and generic listing needs an explicit boundary.
- Flutter detachment is called from put_book_in_organisation_sheet.dart through OrganisationService.makePrivate. Flutter service and widget tests still refer to it. Retire those callers and qualify supported shipped clients before withdrawing the server route.

## Acceptance and continuation

Static checks verified the baseline and new archive manifests, sequence grammar vectors, framed SHA-256 examples, links and per-file document structure. Product verification, freeze, code changes and PRs did not occur. Next resolve qualified membership snapshot projection and provider DDL, finish exact envelope and key adoption, review the remaining Flutter key/administration and engine routing paths, and reconcile the compatibility window before deployment.

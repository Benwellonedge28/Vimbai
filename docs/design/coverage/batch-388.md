

# Batch 388 continuation checkpoint

The repository revision remains `0801fdb6807c99f985a6a8ace878cf9de42345c6`. This documentation-only checkpoint preserves the verified Batch 387 ZIP. Its immediate scope is settled tenancy policy and client/server sync verification. It includes the first independent membership selector in D4.

## Confirmed owner decisions on 2 December 2026

- For an organisation-owned Book, require active membership of its owning organisation. A standalone Book still uses Book membership. Preserve previous state as historical evidence and assess access losses before cutover.
- Follow ADR-010 and retire the existing detach operation. Preserve current Book ownership and historical audit records. Use the existing unregistered-route behavior after withdrawal; a release needs full consumer and compatibility discovery.

These decisions resolve the authority choices recorded in Batch 387. Adapter revision protocols, client compatibility, qualified deployment cutover and conformance remain open. This archive does not modify route registration or application behavior.

## Documents

| Source | Design | Readiness |
|---|---|---|
| `apps/flutter/lib/features/books/data/book_sync_service.dart` | [Specification](../components/apps/flutter/lib/features/books/data/book_sync_service.dart.md) | D2 candidate |
| `apps/flutter/test/features/books/book_sync_offline_test.dart` | [Specification](../components/apps/flutter/test/features/books/book_sync_offline_test.dart.md) | D2 candidate |
| `contracts/openapi/v1/domains/book-membership.yaml` | [Specification](../components/contracts/openapi/v1/domains/book-membership.yaml.md) | D2 candidate |
| `rust/crates/adapters/database/tests/postgres_store.rs` | [Specification](../components/rust/crates/adapters/database/tests/postgres_store.rs.md) | D2 candidate |
| `rust/crates/adapters/database/tests/sqlite_store.rs` | [Specification](../components/rust/crates/adapters/database/tests/sqlite_store.rs.md) | D2 candidate |
| `rust/crates/platform/tenancy/src/access.rs` | [Specification](../components/rust/crates/platform/tenancy/src/access.rs.md) | D4 implementation-ready, isolated membership selector |
| `rust/crates/platform/tenancy/src/organisation.rs` | [Specification](../components/rust/crates/platform/tenancy/src/organisation.rs.md) | D2 candidate |

## Integration and verification

The Flutter client currently advances its registry cursor to the server high-water mark after applying one pull page. The specifications separate the server snapshot target from the local last-applied cursor and make durable page application the cursor's authority. They also require per-entry receipt evidence and preservation of pending entries on failure. PostgreSQL and SQLite fixture requirements distinguish direct provider transaction failures from validation errors that are rejected before a transaction begins.

Static verification established the archive and manifest digest, entry digest and CRC integrity, append-only changes to prior Markdown, complete path retention, and new documentation structure and links. No product tests, source-code edits, freeze or PR.

## Open implementation-readiness work

- Complete exact versioned sync envelope and receipt/cursor schemas, including supported mobile crypto/key providers and historical scopes.
- Finish full source review of remaining offline-sync, Flutter Book lifecycle and API/engine consumers.
- Resolve the provider-neutral membership read interface and policy/authorization adoption, including sync and middleware contexts.
- Complete backend storage tests, migration and provider conformance specifications and expand coverage of remaining repository components.

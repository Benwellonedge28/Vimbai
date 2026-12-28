# Batch 197 — Platform consumer manifest qualification

Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Seven fresh manifests retrieved. All declare normal direct path dependencies on vimbai_common and vimbai_store; no Common feature override. Lockfile identities matched. Source imports, resolved features, execution and migration remain open.

## vimbai_sso

- Manifest: `rust/crates/platform/identity/Cargo.toml`
- Git blob: `028e494cc1fdb6e322430bf8fe475e7df7eeee55`
- Other declared dependencies: base64, chrono, hmac, indexmap, p256, quick-xml, rsa, serde, serde_json, sha2, sha1, getrandom, subtle, bcrypt, unicode-normalization.
- Proposed Common providers: Identifiers, temporal and encoding primitives.
- Retained platform authority: Authentication, federation, sessions.
- Acceptance specification: Reject malformed evidence and ambiguous expiry; never turn parsing failure into authentication success.
- Required evidence: inventory actual imports and callers, resolve Cargo target/features, record baseline and candidate Rust tests and historical replay evidence, review provider ownership and independently approve migration. No migration admitted.

## vimbai_tenancy

- Manifest: `rust/crates/platform/tenancy/Cargo.toml`
- Git blob: `be730440536faee0bd326e32a19a03f84836ae36`
- Other declared dependencies: vimbai_service_offline_sync, serde_json, chrono.
- Proposed Common providers: Identifiers and reference semantics.
- Retained platform authority: Tenant membership and book access.
- Acceptance specification: Reject cross-tenant identifier substitution; preserve book scope.
- Required evidence: inventory actual imports and callers, resolve Cargo target/features, record baseline and candidate Rust tests and historical replay evidence, review provider ownership and independently approve migration. No migration admitted.

## vimbai_cache

- Manifest: `rust/crates/platform/cache/Cargo.toml`
- Git blob: `73fcd2cde90948fdf43fba01426cbca1cce4cf72`
- Other declared dependencies: serde_json.
- Proposed Common providers: Resource arithmetic, timestamps and digests.
- Retained platform authority: Eviction, storage and invalidation.
- Acceptance specification: Reject size overflow before allocation; qualify expiry boundaries.
- Required evidence: inventory actual imports and callers, resolve Cargo target/features, record baseline and candidate Rust tests and historical replay evidence, review provider ownership and independently approve migration. No migration admitted.

## vimbai_service_integrations

- Manifest: `rust/crates/platform/integrations/Cargo.toml`
- Git blob: `b581ec2b8cbfee4ce3e03f7ce59562a037e5c7d1`
- Other declared dependencies: serde_json.
- Proposed Common providers: Exact Money, units and encoding.
- Retained platform authority: Connectors, protocols and orchestration.
- Acceptance specification: Reject malformed amounts and unknown exchange rates; preserve original payload evidence.
- Required evidence: inventory actual imports and callers, resolve Cargo target/features, record baseline and candidate Rust tests and historical replay evidence, review provider ownership and independently approve migration. No migration admitted.

## vimbai_service_events

- Manifest: `rust/crates/platform/events/Cargo.toml`
- Git blob: `805f8a13b4d7ced031c2d1f2437e928b8f424093`
- Other declared dependencies: vimbai_webhooks, serde_json, tokio(sync,rt,time), lapin, futures-util(std).
- Proposed Common providers: Occurrence identifiers and portable evidence.
- Retained platform authority: Publishing, subscriptions and delivery.
- Acceptance specification: Distinguish repeated identical events from conflicting identities; no claim of exactly-once delivery.
- Required evidence: inventory actual imports and callers, resolve Cargo target/features, record baseline and candidate Rust tests and historical replay evidence, review provider ownership and independently approve migration. No migration admitted.

## vimbai_notifications

- Manifest: `rust/crates/platform/notifications/Cargo.toml`
- Git blob: `f1a627b9175d619c5bbe3f4e88a9eb96abfea0df`
- Other declared dependencies: serde_json.
- Proposed Common providers: Locale, temporal and formatting primitives.
- Retained platform authority: Inbox, preferences and delivery.
- Acceptance specification: Locale formatting cannot alter underlying monetary values; reject invalid temporal input.
- Required evidence: inventory actual imports and callers, resolve Cargo target/features, record baseline and candidate Rust tests and historical replay evidence, review provider ownership and independently approve migration. No migration admitted.

## vimbai_service_offline_sync

- Manifest: `rust/crates/platform/offline-sync/Cargo.toml`
- Git blob: `dadce47fcca627bad2989a94a61f53625e258327`
- Other declared dependencies: serde_json.
- Proposed Common providers: Canonical bytes, identifiers and digests.
- Retained platform authority: Sync, conflict handling and encrypted transport.
- Acceptance specification: Replay identical canonical evidence deterministically; preserve conflicting revisions and reject digest mismatch.
- Required evidence: inventory actual imports and callers, resolve Cargo target/features, record baseline and candidate Rust tests and historical replay evidence, review provider ownership and independently approve migration. No migration admitted.

## Cross-platform decisions

Platform identity is vimbai_sso, distinct from vimbai_service_identity. Integrations manifest declares MIT; review licensing separately without changing it. Identity crypto declarations do not authorise Common to implement authentication. Events broker dependencies do not belong in Common. No reverse dependencies on platform or Store. Cumulative manifest inspection 49/63; 14 pending. G1–G7 remain open.

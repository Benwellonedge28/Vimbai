# Ownership

This file owns the proposed documentary boundary for migration cache-only observation and authoritative source revision distinction. Exact master path: `rust/apps/store-move/docs/integration/CACHE_INTEGRATION.md`.

Source: [STORE-MOVE-DESIGN.md](../../STORE-MOVE-DESIGN.md) line 2753, SHA-256 `dc4e104a75baee27b2a3e7db4b280379df0270c168b008f1d85b00106cd24cb6`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own reading or invalidating caches, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `migration_ref; cache_snapshot_ref; source_snapshot_ref; report_revision`; named absent states must remain distinct.
- Specific acceptance relation: if cache revision differs authoritative source snapshot, mark cached observation stale.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
migration cache-only observation and authoritative source revision distinction source inventory
    ↓
rust/apps/store-move/docs/integration/CACHE_INTEGRATION.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate migration cache-only observation and authoritative source revision distinction records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: mark cached observation stale. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (cache revision differs authoritative source snapshot) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `migration_ref; cache_snapshot_ref; source_snapshot_ref; report_revision`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141-RUST-APPS-STORE-MOVE-DOCS-INTEGRATION-CACHE-INTEGRATION-MD` — **NotRun (proposed synthetic example)**: cache revision differs authoritative source snapshot; expected: mark cached observation stale.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

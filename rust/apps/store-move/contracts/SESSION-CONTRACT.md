# Ownership

This file owns the proposed documentary boundary for Store Move reported migration session identity and state lineage. Exact master path: `rust/apps/store-move/contracts/SESSION-CONTRACT.md`.

Source: [STORE-MOVE-DESIGN.md](../STORE-MOVE-DESIGN.md) line 2604, SHA-256 `dc4e104a75baee27b2a3e7db4b280379df0270c168b008f1d85b00106cd24cb6`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own creating live sessions or executing migration, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `migration_ref; session_ref; plan_revision; status_report_ref`; named absent states must remain distinct.
- Specific acceptance relation: if same session label appears under distinct migration IDs, preserve distinct session lineage.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
Store Move reported migration session identity and state lineage source inventory
    ↓
rust/apps/store-move/contracts/SESSION-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Store Move reported migration session identity and state lineage records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: preserve distinct session lineage. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (same session label appears under distinct migration IDs) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `migration_ref; session_ref; plan_revision; status_report_ref`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141-CONTRACTS-SESSION-CONTRACT-MD` — **NotRun (proposed synthetic example)**: same session label appears under distinct migration IDs; expected: preserve distinct session lineage.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

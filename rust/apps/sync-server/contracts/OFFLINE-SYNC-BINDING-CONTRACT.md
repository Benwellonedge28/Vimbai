# Ownership

This file owns the proposed documentary boundary for Sync Server replication metadata and owner result association. Exact master path: `rust/apps/sync-server/contracts/OFFLINE-SYNC-BINDING-CONTRACT.md`.

Source: [SYNC-SERVER-DESIGN.md](../SYNC-SERVER-DESIGN.md) line 2980, SHA-256 `a0be27eba5e98fe3b6de1d64d289cdbf4a1f0999ecb3e1c344f79d9e08027156`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own replicating live data or resolving conflicts, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `sync_operation_ref; request_ref; transport_report_ref; durable_result_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if transport receipt exists but durable result absent, retain transport-only acknowledgement.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
Sync Server replication metadata and owner result association source inventory
    ↓
rust/apps/sync-server/contracts/OFFLINE-SYNC-BINDING-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Sync Server replication metadata and owner result association records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: retain transport-only acknowledgement. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (transport receipt exists but durable result absent) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `sync_operation_ref; request_ref; transport_report_ref; durable_result_ref_or_absent`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141-CONTRACTS-OFFLINE-SYNC-BINDING-CONTRACT-MD` — **NotRun (proposed synthetic example)**: transport receipt exists but durable result absent; expected: retain transport-only acknowledgement.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

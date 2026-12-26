# Ownership

This file owns the proposed documentary boundary for Sync Server pull descriptor and requested snapshot evidence reference. Exact master path: `rust/apps/sync-server/contracts/PULL-HOSTING-CONTRACT.md`.

Source: [SYNC-SERVER-DESIGN.md](../SYNC-SERVER-DESIGN.md) line 2969, SHA-256 `0d2a4250fbf62b83d992094edfe148887c6567a091652facdd700a7b94d87014`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own fetching or sending records, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `pull_request_ref; snapshot_ref; reported_scope_ref; owner_result_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if pull request acknowledged but owner snapshot report absent, retain unresolved transfer status.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
Sync Server pull descriptor and requested snapshot evidence reference source inventory
    ↓
rust/apps/sync-server/contracts/PULL-HOSTING-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Sync Server pull descriptor and requested snapshot evidence reference records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: retain unresolved transfer status. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (pull request acknowledged but owner snapshot report absent) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `pull_request_ref; snapshot_ref; reported_scope_ref; owner_result_ref_or_absent`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141-CONTRACTS-PULL-HOSTING-CONTRACT-MD` — **NotRun (proposed synthetic example)**: pull request acknowledged but owner snapshot report absent; expected: retain unresolved transfer status.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

# Ownership

This file owns the proposed documentary boundary for Sync Server reported interface version pair and compatibility evidence. Exact master path: `rust/apps/sync-server/contracts/NEGOTIATION-CONTRACT.md`.

Source: [SYNC-SERVER-DESIGN.md](../SYNC-SERVER-DESIGN.md) line 2964, SHA-256 `0d2a4250fbf62b83d992094edfe148887c6567a091652facdd700a7b94d87014`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own negotiating real connections or exchanging data, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `peer_descriptor_ref; local_interface_revision; peer_interface_revision; comparison_report_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if peer revision differs from local interface and comparison absent, record compatibility unknown.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
Sync Server reported interface version pair and compatibility evidence source inventory
    ↓
rust/apps/sync-server/contracts/NEGOTIATION-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Sync Server reported interface version pair and compatibility evidence records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: record compatibility unknown. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (peer revision differs from local interface and comparison absent) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `peer_descriptor_ref; local_interface_revision; peer_interface_revision; comparison_report_ref_or_absent`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141-CONTRACTS-NEGOTIATION-CONTRACT-MD` — **NotRun (proposed synthetic example)**: peer revision differs from local interface and comparison absent; expected: record compatibility unknown.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

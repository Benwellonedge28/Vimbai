# Ownership

This file owns the proposed documentary boundary for Worker reported workload ownership claim reference and epoch metadata. Exact master path: `rust/apps/worker/contracts/OWNERSHIP-BINDING-CONTRACT.md`.

Source: [WORKER-DESIGN.md](../WORKER-DESIGN.md) line 3191, SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own seizing work or implementing leases, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `occurrence_ref; claimed_owner_ref; owner_epoch_ref; claim_report_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if claim report cites older epoch than declared observation, retain stale claim report, no authority inference.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
Worker reported workload ownership claim reference and epoch metadata source inventory
    ↓
rust/apps/worker/contracts/OWNERSHIP-BINDING-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Worker reported workload ownership claim reference and epoch metadata records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: retain stale claim report, no authority inference. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (claim report cites older epoch than declared observation) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `occurrence_ref; claimed_owner_ref; owner_epoch_ref; claim_report_ref_or_absent`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141-CONTRACTS-OWNERSHIP-BINDING-CONTRACT-MD` — **NotRun (proposed synthetic example)**: claim report cites older epoch than declared observation; expected: retain stale claim report, no authority inference.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

# Ownership

This file owns the proposed documentary boundary for Worker Automation occurrence reference scoped by rule revision. Exact master path: `rust/apps/worker/contracts/OCCURRENCE-BINDING-CONTRACT.md`.

Source: [WORKER-DESIGN.md](../WORKER-DESIGN.md) line 3192, SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own generating occurrences or scheduling actual work, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `rule_ref; rule_revision; occurrence_ref; owner_report_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if same date label from two rule revisions, keep occurrences distinct.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
Worker Automation occurrence reference scoped by rule revision source inventory
    ↓
rust/apps/worker/contracts/OCCURRENCE-BINDING-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Worker Automation occurrence reference scoped by rule revision records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: keep occurrences distinct. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (same date label from two rule revisions) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `rule_ref; rule_revision; occurrence_ref; owner_report_ref_or_absent`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141-CONTRACTS-OCCURRENCE-BINDING-CONTRACT-MD` — **NotRun (proposed synthetic example)**: same date label from two rule revisions; expected: keep occurrences distinct.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

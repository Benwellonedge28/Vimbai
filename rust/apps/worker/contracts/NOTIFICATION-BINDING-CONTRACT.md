# Ownership

This file owns the proposed documentary boundary for Worker notification delivery evidence distinct from workload effect. Exact master path: `rust/apps/worker/contracts/NOTIFICATION-BINDING-CONTRACT.md`.

Source: [WORKER-DESIGN.md](../WORKER-DESIGN.md) line 3209, SHA-256 `5fe091c9213070eadec2968738d39f03ecca24fb6969e50a6175a7737feaf60e`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own sending notifications or retrying delivery, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `occurrence_ref; notification_ref; delivery_report_ref_or_absent; operation_report_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if operation complete while notification delivery unreported, preserve separate states.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
Worker notification delivery evidence distinct from workload effect source inventory
    ↓
rust/apps/worker/contracts/NOTIFICATION-BINDING-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Worker notification delivery evidence distinct from workload effect records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: preserve separate states. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (operation complete while notification delivery unreported) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `occurrence_ref; notification_ref; delivery_report_ref_or_absent; operation_report_ref_or_absent`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141-CONTRACTS-NOTIFICATION-BINDING-CONTRACT-MD` — **NotRun (proposed synthetic example)**: operation complete while notification delivery unreported; expected: preserve separate states.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

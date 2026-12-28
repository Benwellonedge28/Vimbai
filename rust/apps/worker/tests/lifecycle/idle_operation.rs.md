# Ownership

This file owns the proposed documentary boundary for synthetic idle report versus occurrence inventory completeness case. Exact master path: `rust/apps/worker/tests/lifecycle/idle_operation.rs`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3543, SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own operating actual worker, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `host_instance_ref; reviewed_schedule_scope_ref; idle_report_ref; completeness_status`; named absent states must remain distinct.
- Specific acceptance relation: if idle report only covers partial schedule inventory, do not infer no due work.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
synthetic idle report versus occurrence inventory completeness case source inventory
    ↓
rust/apps/worker/tests/lifecycle/idle_operation.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate synthetic idle report versus occurrence inventory completeness case records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: do not infer no due work. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (idle report only covers partial schedule inventory) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `host_instance_ref; reviewed_schedule_scope_ref; idle_report_ref; completeness_status`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141B-RUST-APPS-WORKER-TESTS-LIFECYCLE-IDLE-OPERATION-RS` — **NotRun (proposed synthetic example)**: idle report only covers partial schedule inventory; expected: do not infer no due work.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

# Ownership

This file owns the proposed documentary boundary for synthetic schedule update report separate from effect receipt. Exact master path: `rust/apps/worker/tests/finalisation/schedule_update_failure.rs`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3581, SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own advancing schedules or replaying operation, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `occurrence_ref; schedule_ref; schedule_update_report_ref; owner_effect_ref`; named absent states must remain distinct.
- Specific acceptance relation: if schedule update failure reported after effect report complete, retain completed effect and failed schedule update separately.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
synthetic schedule update report separate from effect receipt source inventory
    ↓
rust/apps/worker/tests/finalisation/schedule_update_failure.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate synthetic schedule update report separate from effect receipt records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: retain completed effect and failed schedule update separately. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (schedule update failure reported after effect report complete) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `occurrence_ref; schedule_ref; schedule_update_report_ref; owner_effect_ref`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141B-RUST-APPS-WORKER-TESTS-FINALISATION-SCHEDULE-UPDATE-FAILURE-RS` — **NotRun (proposed synthetic example)**: schedule update failure reported after effect report complete; expected: retain completed effect and failed schedule update separately.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

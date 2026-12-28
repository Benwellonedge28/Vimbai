# Ownership

This file owns the proposed documentary boundary for synthetic partly completed item evidence scope fixture. Exact master path: `rust/apps/worker/tests/execution/partial_completion.rs`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3574, SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own processing or completing items, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `occurrence_ref; manifest_ref; completed_item_refs; unresolved_item_refs`; named absent states must remain distinct.
- Specific acceptance relation: if item appears in both completed and unresolved report sets, flag conflict and retain both claims.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
synthetic partly completed item evidence scope fixture source inventory
    ↓
rust/apps/worker/tests/execution/partial_completion.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate synthetic partly completed item evidence scope fixture records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: flag conflict and retain both claims. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (item appears in both completed and unresolved report sets) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `occurrence_ref; manifest_ref; completed_item_refs; unresolved_item_refs`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141B-RUST-APPS-WORKER-TESTS-EXECUTION-PARTIAL-COMPLETION-RS` — **NotRun (proposed synthetic example)**: item appears in both completed and unresolved report sets; expected: flag conflict and retain both claims.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

# Ownership

This file owns the proposed documentary boundary for synthetic progress versus durable checkpoint evidence case. Exact master path: `rust/apps/worker/tests/execution/durable_checkpoint.rs`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3573, SHA-256 `5fe091c9213070eadec2968738d39f03ecca24fb6969e50a6175a7737feaf60e`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own writing or resuming actual checkpoints, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `occurrence_ref; progress_report_ref; checkpoint_receipt_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if progress reported at item 7 with no durable checkpoint receipt, checkpoint status remains unverified.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
synthetic progress versus durable checkpoint evidence case source inventory
    ↓
rust/apps/worker/tests/execution/durable_checkpoint.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate synthetic progress versus durable checkpoint evidence case records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: checkpoint status remains unverified. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (progress reported at item 7 with no durable checkpoint receipt) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `occurrence_ref; progress_report_ref; checkpoint_receipt_ref_or_absent`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141B-RUST-APPS-WORKER-TESTS-EXECUTION-DURABLE-CHECKPOINT-RS` — **NotRun (proposed synthetic example)**: progress reported at item 7 with no durable checkpoint receipt; expected: checkpoint status remains unverified.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

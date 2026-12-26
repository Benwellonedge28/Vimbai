# Ownership

This file owns the proposed documentary boundary for synthetic original migration identity persistence case. Exact master path: `rust/apps/store-move/tests/recovery/repeated_recovery.rs`.

Source: [STORE-MOVE-DESIGN.md](../../STORE-MOVE-DESIGN.md) line 3069, SHA-256 `4201802cb1ccda8718bef866f898b71d12aad6ae4af51579b2923fe7753587ef`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own performing repeated recovery, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `migration_ref; recovery_attempt_refs; original_checkpoint_ref; report_revision`; named absent states must remain distinct.
- Specific acceptance relation: if second recovery report cites unrelated original checkpoint, flag lineage inconsistency.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
synthetic original migration identity persistence case source inventory
    ↓
rust/apps/store-move/tests/recovery/repeated_recovery.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate synthetic original migration identity persistence case records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: flag lineage inconsistency. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (second recovery report cites unrelated original checkpoint) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `migration_ref; recovery_attempt_refs; original_checkpoint_ref; report_revision`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141B-RUST-APPS-STORE-MOVE-TESTS-RECOVERY-REPEATED-RECOVERY-RS` — **NotRun (proposed synthetic example)**: second recovery report cites unrelated original checkpoint; expected: flag lineage inconsistency.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

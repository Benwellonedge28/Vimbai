# Ownership

This file owns the proposed documentary boundary for synthetic prior/current host revision evidence case. Exact master path: `rust/apps/worker/tests/lifecycle/restart.rs`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3545, SHA-256 `5fe091c9213070eadec2968738d39f03ecca24fb6969e50a6175a7737feaf60e`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own restarting process, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `prior_host_instance_ref; current_host_instance_ref; persisted_occurrence_refs; report_revision`; named absent states must remain distinct.
- Specific acceptance relation: if display name same but instance reference differs, keep host reports distinct while occurrence refs stable.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
synthetic prior/current host revision evidence case source inventory
    ↓
rust/apps/worker/tests/lifecycle/restart.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate synthetic prior/current host revision evidence case records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: keep host reports distinct while occurrence refs stable. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (display name same but instance reference differs) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `prior_host_instance_ref; current_host_instance_ref; persisted_occurrence_refs; report_revision`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141B-RUST-APPS-WORKER-TESTS-LIFECYCLE-RESTART-RS` — **NotRun (proposed synthetic example)**: display name same but instance reference differs; expected: keep host reports distinct while occurrence refs stable.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

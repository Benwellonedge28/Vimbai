# Ownership

This file owns the proposed documentary boundary for synthetic host startup report attribution case. Exact master path: `rust/apps/worker/tests/lifecycle/startup.rs`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3541, SHA-256 `5fe091c9213070eadec2968738d39f03ecca24fb6969e50a6175a7737feaf60e`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140 documentary overlays. This file is an inert design only.

# Does not own

This file does not own starting real process, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `host_instance_ref; startup_report_ref; prerequisite_report_refs`; named absent states must remain distinct.
- Specific acceptance relation: if startup report exists but required dependency report absent, mark readiness not established.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
synthetic host startup report attribution case source inventory
    ↓
rust/apps/worker/tests/lifecycle/startup.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate synthetic host startup report attribution case records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: mark readiness not established. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (startup report exists but required dependency report absent) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `host_instance_ref; startup_report_ref; prerequisite_report_refs`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS141B-RUST-APPS-WORKER-TESTS-LIFECYCLE-STARTUP-RS` — **NotRun (proposed synthetic example)**: startup report exists but required dependency report absent; expected: mark readiness not established.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

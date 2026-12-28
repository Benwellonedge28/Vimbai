# Ownership

This file owns the proposed documentary boundary for proposed Worker workload inventory measurement evidence. Exact master path: `rust/apps/worker/benches/workload_discovery.rs`.

Source: [WORKER-DESIGN.md](../WORKER-DESIGN.md) line 3677, SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140, 141 documentary overlays. This file is an inert design only.

# Does not own

This file does not own listing private workloads or scheduling, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `BenchSample{fixture_scope_ref,expected_workload_count,discovered_workload_count,continuation_status,elapsed_duration_ref}`; named absent states must remain distinct.
- Specific acceptance relation: if reported continuation unresolved while sample claims full discovery, mark partial coverage.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
proposed Worker workload inventory measurement evidence source inventory
    ↓
rust/apps/worker/benches/workload_discovery.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate proposed Worker workload inventory measurement evidence records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: mark partial coverage. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (reported continuation unresolved while sample claims full discovery) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `BenchSample{fixture_scope_ref,expected_workload_count,discovered_workload_count,continuation_status,elapsed_duration_ref}`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS142-RUST-APPS-WORKER-BENCHES-WORKLOAD-DISCOVERY-RS` — **NotRun (proposed synthetic example)**: reported continuation unresolved while sample claims full discovery; expected: mark partial coverage.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

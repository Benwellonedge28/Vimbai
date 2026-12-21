# Ownership

This file owns the proposed documentary boundary for Rust gateway breaker recovery report metadata fixture. Exact master path: `rust/crates/adapters/gateway/tests/fault_injection/circuit_breaker_recovery.rs`.

Source: [RUST-GATEWAY-DESIGN.md](../../RUST-GATEWAY-DESIGN.md) line 2998, SHA-256 `6216696d253daa5a6df5adfbac724f6c65a646280dc52813db046d364969b2f2`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140, 141 documentary overlays. This file is an inert design only.

# Does not own

This file does not own operating actual circuit breaker, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `rust_profile_ref; upstream_ref; prior_observation_ref; recovery_report_ref`; named absent states must remain distinct.
- Specific acceptance relation: if Rust recovery report references prior profile while current profile differs, hold recovery claim as stale profile evidence.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
Rust gateway breaker recovery report metadata fixture source inventory
    ↓
rust/crates/adapters/gateway/tests/fault_injection/circuit_breaker_recovery.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Rust gateway breaker recovery report metadata fixture records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: hold recovery claim as stale profile evidence. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (Rust recovery report references prior profile while current profile differs) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `rust_profile_ref; upstream_ref; prior_observation_ref; recovery_report_ref`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS142B-GATEWAY-TESTS-FAULT-INJECTION-CIRCUIT-BREAKER-RECOVERY-RS` — **NotRun (proposed synthetic example)**: Rust recovery report references prior profile while current profile differs; expected: hold recovery claim as stale profile evidence.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

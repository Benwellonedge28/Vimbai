# Ownership

This file owns the proposed documentary boundary for Rust connection-pool evidence coverage fixture. Exact master path: `rust/crates/adapters/gateway/tests/fault_injection/connection_exhaustion.rs`.

Source: [RUST-GATEWAY-DESIGN.md](../../RUST-GATEWAY-DESIGN.md) line 2995, SHA-256 `6216696d253daa5a6df5adfbac724f6c65a646280dc52813db046d364969b2f2`. Preview pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138, 139, 140, 141 documentary overlays. This file is an inert design only.

# Does not own

This file does not own opening or exhausting actual connections, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Proposed typed fields: `rust_profile_ref; declared_pool_ref; measured_scope_ref; exhaustion_report_ref`; named absent states must remain distinct.
- Specific acceptance relation: if reported exhaustion from one pool but descriptor references another, flag resource attribution conflict.
- The record is a versioned, independently attributable assertion, not evidence of completion by itself.

# Integration

```text
Rust connection-pool evidence coverage fixture source inventory
    ↓
rust/crates/adapters/gateway/tests/fault_injection/connection_exhaustion.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Rust connection-pool evidence coverage fixture records; review chunks may be bounded, but their completeness and source revision must remain explicit. No truncation can be represented as a complete inventory.

# Determinism

For the same pinned fields, version and fixture, the classification must be: flag resource attribution conflict. Changing a reportable source revision creates new evidence rather than silently replacing old.

# Resource safety

Review bounded synthetic records only; no live data or credential material. Exhausted review capacity produces an explicit partial disposition and never implicit completion.

# Errors

The case-specific discrepancy (reported exhaustion from one pool but descriptor references another) must be preserved as an attributable review finding. Missing, invalid, stale and conflicting references are distinct; unknown owner outcomes cannot be converted to success.

# Serialization

Version the documentary envelope containing `rust_profile_ref; declared_pool_ref; measured_scope_ref; exhaustion_report_ref`, input revision and review disposition. Preserve opaque identifiers, field absence versus empty label, and provenance rather than deriving authority from display text. This is not active wire/configuration schema.

# Testing

- `APPS142B-GATEWAY-TESTS-FAULT-INJECTION-CONNECTION-EXHAUSTION-RS` — **NotRun (proposed synthetic example)**: reported exhaustion from one pool but descriptor references another; expected: flag resource attribution conflict.
- Synthetic record round-trip preserves the named fields, source attribution and unresolved state. No live request or execution occurs.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and independently executed test evidence are available.

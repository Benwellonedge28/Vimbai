# Ownership

This file owns the proposed documentary boundary for static route-method comparison finding. Exact master path: `rust/xtask/gateway/verification/incompatible_methods.rs`.

Source: [XTASK-DESIGN.md](../../XTASK-DESIGN.md) line 1597, SHA-256 `7a2870f3b2e23f48c62a4a9b7b19aa5e76964db722a7abc84d8d3a853e428bea`. Preview pin ad1ab92eba34d692aa4ab992876ee5d7a72c7b52 with 136 and 138 documentary overlays. This file is an inert design only.

# Does not own

This file does not own issuing requests or bypassing endpoint authorization, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `route_ref; method_set; expected_method_set; revision`; named absent states must remain distinct.
- Specific acceptance relation: if declared route method GET versus expected POST, record mismatch.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
static route-method comparison finding source inventory
    ↓
rust/xtask/gateway/verification/incompatible_methods.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate static route-method comparison finding records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: record mismatch. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (declared route method GET versus expected POST) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `route_ref; method_set; expected_method_set; revision`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `EXT139-GATEWAY-VERIFICATION-INCOMPATIBLE-METHODS-RS` — **NotRun (proposed synthetic example)**: declared route method GET versus expected POST; expected: record mismatch.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

# Ownership

This file owns the proposed documentary boundary for power interruption evidence attribution metadata. Exact master path: `rust/apps/local-runtime/docs/verification/POWER_FAILURE_VERIFICATION.md`.

Source: [LOCAL-RUNTIME-DESIGN.md](../../LOCAL-RUNTIME-DESIGN.md) line 2817, SHA-256 `8b8ca316a0e69d0e0cd60172f75f6c85ca6b29f6b7a776ff8b3b68cd35955d15`. Preview pin ad1ab92eba34d692aa4ab992876ee5d7a72c7b52 with 136, 138 and current 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own causing power failure or operating devices, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `host_ref; power_event_ref; resulting_status_report_ref`; named absent states must remain distinct.
- Specific acceptance relation: if fixture power report recorded but no owner outcome report, preserve unknown resulting state.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
power interruption evidence attribution metadata source inventory
    ↓
rust/apps/local-runtime/docs/verification/POWER_FAILURE_VERIFICATION.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate power interruption evidence attribution metadata records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: preserve unknown resulting state. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (fixture power report recorded but no owner outcome report) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `host_ref; power_event_ref; resulting_status_report_ref`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `RUNTIME-HELD139-RUST-APPS-LOCAL-RUNTIME-DOCS-VERIFICATION-POWER-FAILURE-VERIFICATION-MD` — **NotRun (proposed synthetic example)**: fixture power report recorded but no owner outcome report; expected: preserve unknown resulting state.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

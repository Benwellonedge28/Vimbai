# Ownership

This file owns the proposed documentary boundary for local runtime power-event observation citation metadata. Exact master path: `rust/apps/local-runtime/contracts/POWER-INTEGRATION-CONTRACT.md`.

Source: [LOCAL-RUNTIME-DESIGN.md](../LOCAL-RUNTIME-DESIGN.md) line 2508, SHA-256 `8b8ca316a0e69d0e0cd60172f75f6c85ca6b29f6b7a776ff8b3b68cd35955d15`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own controlling power or restarting actual host, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `host_ref; reported_power_event_ref; state_report_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if power event report exists without resultant host state evidence, retain state unknown.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
local runtime power-event observation citation metadata source inventory
    ↓
rust/apps/local-runtime/contracts/POWER-INTEGRATION-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate local runtime power-event observation citation metadata records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: retain state unknown. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (power event report exists without resultant host state evidence) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `host_ref; reported_power_event_ref; state_report_ref_or_absent`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-CONTRACTS-POWER-INTEGRATION-CONTRACT-MD` — **NotRun (proposed synthetic example)**: power event report exists without resultant host state evidence; expected: retain state unknown.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

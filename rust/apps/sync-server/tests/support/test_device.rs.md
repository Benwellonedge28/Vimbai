# Ownership

This file owns the proposed documentary boundary for static synthetic device metadata fixture. Exact master path: `rust/apps/sync-server/tests/support/test_device.rs`.

Source: [SYNC-SERVER-DESIGN.md](../../SYNC-SERVER-DESIGN.md) line 3314, SHA-256 `a0be27eba5e98fe3b6de1d64d289cdbf4a1f0999ecb3e1c344f79d9e08027156`. Preview pin ad1ab92eba34d692aa4ab992876ee5d7a72c7b52 with 136, 138 and current 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own registering or authenticating real devices, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `fake_device_ref; fake_owner_ref; fixture_revision`; named absent states must remain distinct.
- Specific acceptance relation: if two fake devices share human-readable label, retain opaque IDs.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
static synthetic device metadata fixture source inventory
    ↓
rust/apps/sync-server/tests/support/test_device.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate static synthetic device metadata fixture records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: retain opaque IDs. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (two fake devices share human-readable label) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `fake_device_ref; fake_owner_ref; fixture_revision`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `RUNTIME-HELD139-RUST-APPS-SYNC-SERVER-TESTS-SUPPORT-TEST-DEVICE-RS` — **NotRun (proposed synthetic example)**: two fake devices share human-readable label; expected: retain opaque IDs.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

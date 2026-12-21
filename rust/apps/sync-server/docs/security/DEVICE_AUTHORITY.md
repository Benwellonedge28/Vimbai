# Ownership

This file owns the proposed documentary boundary for reported device owner and policy evidence citation. Exact master path: `rust/apps/sync-server/docs/security/DEVICE_AUTHORITY.md`.

Source: [SYNC-SERVER-DESIGN.md](../../SYNC-SERVER-DESIGN.md) line 3124, SHA-256 `a0be27eba5e98fe3b6de1d64d289cdbf4a1f0999ecb3e1c344f79d9e08027156`. Preview pin ad1ab92eba34d692aa4ab992876ee5d7a72c7b52 with 136, 138 and current 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own trusting device or authenticating clients, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `device_ref; subject_ref; device_report_ref; policy_revision`; named absent states must remain distinct.
- Specific acceptance relation: if device label supplied without owner report, mark device authority unverified.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
reported device owner and policy evidence citation source inventory
    ↓
rust/apps/sync-server/docs/security/DEVICE_AUTHORITY.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate reported device owner and policy evidence citation records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: mark device authority unverified. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (device label supplied without owner report) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `device_ref; subject_ref; device_report_ref; policy_revision`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `RUNTIME-HELD139-RUST-APPS-SYNC-SERVER-DOCS-SECURITY-DEVICE-AUTHORITY-MD` — **NotRun (proposed synthetic example)**: device label supplied without owner report; expected: mark device authority unverified.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

# Ownership

This file owns the proposed documentary boundary for reported session revocation evidence reference. Exact master path: `rust/apps/sync-server/docs/security/SESSION_REVOCATION.md`.

Source: [SYNC-SERVER-DESIGN.md](../../SYNC-SERVER-DESIGN.md) line 3126, SHA-256 `0d2a4250fbf62b83d992094edfe148887c6567a091652facdd700a7b94d87014`. Preview pin ad1ab92eba34d692aa4ab992876ee5d7a72c7b52 with 136, 138 and current 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own revoking sessions or authenticating clients, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `session_ref; revocation_report_ref; owner_revision`; named absent states must remain distinct.
- Specific acceptance relation: if session revocation label missing owner report, mark revocation evidence incomplete.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
reported session revocation evidence reference source inventory
    ↓
rust/apps/sync-server/docs/security/SESSION_REVOCATION.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate reported session revocation evidence reference records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: mark revocation evidence incomplete. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (session revocation label missing owner report) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `session_ref; revocation_report_ref; owner_revision`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `RUNTIME-HELD139-RUST-APPS-SYNC-SERVER-DOCS-SECURITY-SESSION-REVOCATION-MD` — **NotRun (proposed synthetic example)**: session revocation label missing owner report; expected: mark revocation evidence incomplete.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

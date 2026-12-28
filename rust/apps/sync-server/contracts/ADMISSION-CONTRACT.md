# Ownership

This file owns the proposed documentary boundary for sync server reported admission status and authoritative evidence reference. Exact master path: `rust/apps/sync-server/contracts/ADMISSION-CONTRACT.md`.

Source: [SYNC-SERVER-DESIGN.md](../SYNC-SERVER-DESIGN.md) line 2965, SHA-256 `0d2a4250fbf62b83d992094edfe148887c6567a091652facdd700a7b94d87014`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own admitting or rejecting live sessions, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `request_ref; admission_report_ref; authority_report_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if reported accepted but authority report missing, retain unverified admission.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
sync server reported admission status and authoritative evidence reference source inventory
    ↓
rust/apps/sync-server/contracts/ADMISSION-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate sync server reported admission status and authoritative evidence reference records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: retain unverified admission. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (reported accepted but authority report missing) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `request_ref; admission_report_ref; authority_report_ref_or_absent`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-CONTRACTS-ADMISSION-CONTRACT-MD` — **NotRun (proposed synthetic example)**: reported accepted but authority report missing; expected: retain unverified admission.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

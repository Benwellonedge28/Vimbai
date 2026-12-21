# Ownership

This file owns the proposed documentary boundary for XTASK documented version comparison input identity. Exact master path: `rust/xtask/contracts/contract_version.rs`.

Source: [XTASK-DESIGN.md](../XTASK-DESIGN.md) line 1493, SHA-256 `7a2870f3b2e23f48c62a4a9b7b19aa5e76964db722a7abc84d8d3a853e428bea`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own changing compatibility policy, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `contract_ref; from_revision; to_revision; comparison_report_ref`; named absent states must remain distinct.
- Specific acceptance relation: if comparison report applies to unrelated revision pair, mark evidence mismatch.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
XTASK documented version comparison input identity source inventory
    ↓
rust/xtask/contracts/contract_version.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate XTASK documented version comparison input identity records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: mark evidence mismatch. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (comparison report applies to unrelated revision pair) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `contract_ref; from_revision; to_revision; comparison_report_ref`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-CONTRACTS-CONTRACT-VERSION-RS` — **NotRun (proposed synthetic example)**: comparison report applies to unrelated revision pair; expected: mark evidence mismatch.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

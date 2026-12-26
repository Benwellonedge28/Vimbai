# Ownership

This file owns the proposed documentary boundary for Worker transaction owner evidence citation distinct from workload result. Exact master path: `rust/apps/worker/contracts/TRANSACTION-BINDING-CONTRACT.md`.

Source: [WORKER-DESIGN.md](../WORKER-DESIGN.md) line 3208, SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own committing or reconciling transactions, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `occurrence_ref; transaction_ref; commitment_report_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if worker says completed but no transaction owner report, mark transaction status unknown.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
Worker transaction owner evidence citation distinct from workload result source inventory
    ↓
rust/apps/worker/contracts/TRANSACTION-BINDING-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Worker transaction owner evidence citation distinct from workload result records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: mark transaction status unknown. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (worker says completed but no transaction owner report) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `occurrence_ref; transaction_ref; commitment_report_ref_or_absent`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-CONTRACTS-TRANSACTION-BINDING-CONTRACT-MD` — **NotRun (proposed synthetic example)**: worker says completed but no transaction owner report; expected: mark transaction status unknown.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

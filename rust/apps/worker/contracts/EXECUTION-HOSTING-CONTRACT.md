# Ownership

This file owns the proposed documentary boundary for Worker workload hosting contract reference with occurrence context. Exact master path: `rust/apps/worker/contracts/EXECUTION-HOSTING-CONTRACT.md`.

Source: [WORKER-DESIGN.md](../WORKER-DESIGN.md) line 3190, SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own starting worker or running jobs, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `host_ref; workload_ref; occurrence_ref; runtime_contract_revision`; named absent states must remain distinct.
- Specific acceptance relation: if host report cites another occurrence, flag attribution conflict.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
Worker workload hosting contract reference with occurrence context source inventory
    ↓
rust/apps/worker/contracts/EXECUTION-HOSTING-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Worker workload hosting contract reference with occurrence context records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: flag attribution conflict. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (host report cites another occurrence) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `host_ref; workload_ref; occurrence_ref; runtime_contract_revision`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-CONTRACTS-EXECUTION-HOSTING-CONTRACT-MD` — **NotRun (proposed synthetic example)**: host report cites another occurrence; expected: flag attribution conflict.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

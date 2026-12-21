# Ownership

This file owns the proposed documentary boundary for Worker Automation rule and occurrence metadata reference. Exact master path: `rust/apps/worker/contracts/AUTOMATION-BINDING-CONTRACT.md`.

Source: [WORKER-DESIGN.md](../WORKER-DESIGN.md) line 3195, SHA-256 `5fe091c9213070eadec2968738d39f03ecca24fb6969e50a6175a7737feaf60e`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own evaluating rules or enacting automation, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `workload_ref; rule_ref; occurrence_report_ref_or_absent; rule_revision`; named absent states must remain distinct.
- Specific acceptance relation: if workload descriptor cites rule R2 and occurrence report R1, preserve historical revision association.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
Worker Automation rule and occurrence metadata reference source inventory
    ↓
rust/apps/worker/contracts/AUTOMATION-BINDING-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Worker Automation rule and occurrence metadata reference records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: preserve historical revision association. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (workload descriptor cites rule R2 and occurrence report R1) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `workload_ref; rule_ref; occurrence_report_ref_or_absent; rule_revision`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-CONTRACTS-AUTOMATION-BINDING-CONTRACT-MD` — **NotRun (proposed synthetic example)**: workload descriptor cites rule R2 and occurrence report R1; expected: preserve historical revision association.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

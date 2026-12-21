# Ownership

This file owns the proposed documentary boundary for XTASK CI gate evidence contract. Exact master path: `rust/xtask/contracts/CI-VERIFICATION-CONTRACT.md`.

Source: [XTASK-DESIGN.md](../XTASK-DESIGN.md) line 3119, SHA-256 `7a2870f3b2e23f48c62a4a9b7b19aa5e76964db722a7abc84d8d3a853e428bea`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own executing or modifying workflow, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `workflow_ref; required_gate_refs; reported_results; input_revision`; named absent states must remain distinct.
- Specific acceptance relation: if required job reports skipped, retain NotRun distinct from Pass.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
XTASK CI gate evidence contract source inventory
    ↓
rust/xtask/contracts/CI-VERIFICATION-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate XTASK CI gate evidence contract records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: retain NotRun distinct from Pass. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (required job reports skipped) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `workflow_ref; required_gate_refs; reported_results; input_revision`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-CONTRACTS-CI-VERIFICATION-CONTRACT-MD` — **NotRun (proposed synthetic example)**: required job reports skipped; expected: retain NotRun distinct from Pass.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

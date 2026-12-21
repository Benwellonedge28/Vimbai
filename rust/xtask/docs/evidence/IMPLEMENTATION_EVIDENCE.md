# Ownership

This file owns the proposed documentary boundary for distinction between source and design presence. Exact master path: `rust/xtask/docs/evidence/IMPLEMENTATION_EVIDENCE.md`.

Source: [XTASK-DESIGN.md](../../XTASK-DESIGN.md) line 3248, SHA-256 `7a2870f3b2e23f48c62a4a9b7b19aa5e76964db722a7abc84d8d3a853e428bea`. Preview pin ad1ab92eba34d692aa4ab992876ee5d7a72c7b52 with 136 and 138 documentary overlays. This file is an inert design only.

# Does not own

This file does not own asserting runtime implementation readiness, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `planned_path_ref; companion_ref; source_ref_or_absent; test_report_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if companion exists but no implementation or test evidence, record design-only disposition.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
distinction between source and design presence source inventory
    ↓
rust/xtask/docs/evidence/IMPLEMENTATION_EVIDENCE.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate distinction between source and design presence records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: record design-only disposition. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (companion exists but no implementation or test evidence) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `planned_path_ref; companion_ref; source_ref_or_absent; test_report_ref_or_absent`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `EXT139-RUST-XTASK-DOCS-EVIDENCE-IMPLEMENTATION-EVIDENCE-MD` — **NotRun (proposed synthetic example)**: companion exists but no implementation or test evidence; expected: record design-only disposition.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

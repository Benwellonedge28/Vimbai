# Ownership

This file owns the proposed documentary boundary for resource profile test coverage evidence. Exact master path: `rust/apps/worker/docs/verification/RESOURCE_VERIFICATION.md`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3386, SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`. Preview pin ad1ab92eba34d692aa4ab992876ee5d7a72c7b52 with 136, 138 and current 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own allocating live resources, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `fixture_profile_ref; declared_budget_ref; observed_report_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if test report from unrestricted profile used for constrained fixture, mark evidence incompatible.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
resource profile test coverage evidence source inventory
    ↓
rust/apps/worker/docs/verification/RESOURCE_VERIFICATION.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate resource profile test coverage evidence records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: mark evidence incompatible. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (test report from unrestricted profile used for constrained fixture) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `fixture_profile_ref; declared_budget_ref; observed_report_ref_or_absent`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `RUNTIME-HELD139-RUST-APPS-WORKER-DOCS-VERIFICATION-RESOURCE-VERIFICATION-MD` — **NotRun (proposed synthetic example)**: test report from unrestricted profile used for constrained fixture; expected: mark evidence incompatible.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

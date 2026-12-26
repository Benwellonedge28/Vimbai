# Ownership

This file owns the proposed documentary boundary for static fake actor identity report fixture. Exact master path: `rust/apps/worker/tests/support/test_identity.rs`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3528, SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`. Preview pin ad1ab92eba34d692aa4ab992876ee5d7a72c7b52 with 136, 138 and current 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own accessing identity accounts or credentials, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `fake_actor_ref; fixture_owner_ref; fake_scope_ref`; named absent states must remain distinct.
- Specific acceptance relation: if two fake actors share display label under differing IDs, retain independent references.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
static fake actor identity report fixture source inventory
    ↓
rust/apps/worker/tests/support/test_identity.rs documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate static fake actor identity report fixture records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: retain independent references. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (two fake actors share display label under differing IDs) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `fake_actor_ref; fixture_owner_ref; fake_scope_ref`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `RUNTIME-HELD139-RUST-APPS-WORKER-TESTS-SUPPORT-TEST-IDENTITY-RS` — **NotRun (proposed synthetic example)**: two fake actors share display label under differing IDs; expected: retain independent references.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

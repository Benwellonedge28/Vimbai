# Ownership

This file owns the proposed documentary boundary for address descriptor logical identity versus path aliases. Exact master path: `rust/crates/adapters/gateway/docs/architecture/addressing-model.md`.

Source: [RUST-GATEWAY-DESIGN.md](../../RUST-GATEWAY-DESIGN.md) line 3238, SHA-256 `6216696d253daa5a6df5adfbac724f6c65a646280dc52813db046d364969b2f2`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own adding live route aliases, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `address_ref; service_ref; alias_ref_or_absent; revision`; named absent states must remain distinct.
- Specific acceptance relation: if deprecated alias points to same label but different address ID, record identity discrepancy.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
address descriptor logical identity versus path aliases source inventory
    ↓
rust/crates/adapters/gateway/docs/architecture/addressing-model.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate address descriptor logical identity versus path aliases records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: record identity discrepancy. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (deprecated alias points to same label but different address ID) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `address_ref; service_ref; alias_ref_or_absent; revision`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-GATEWAY-DOCS-ARCHITECTURE-ADDRESSING-MODEL-MD` — **NotRun (proposed synthetic example)**: deprecated alias points to same label but different address ID; expected: record identity discrepancy.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

# Ownership

This file owns the proposed documentary boundary for service and product catalogue record reference pairing. Exact master path: `rust/crates/adapters/gateway/docs/integration/CATALOGUE_INTEGRATION.md`.

Source: [RUST-GATEWAY-DESIGN.md](../../RUST-GATEWAY-DESIGN.md) line 3204, SHA-256 `6216696d253daa5a6df5adfbac724f6c65a646280dc52813db046d364969b2f2`. Preview pin ad1ab92eba34d692aa4ab992876ee5d7a72c7b52 with 136 and 138 documentary overlays. This file is an inert design only.

# Does not own

This file does not own changing catalogue or validating real sales, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `service_ref; catalogue_ref; schema_revision`; named absent states must remain distinct.
- Specific acceptance relation: if gateway path label used instead of product identity, mark missing opaque identity.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
service and product catalogue record reference pairing source inventory
    ↓
rust/crates/adapters/gateway/docs/integration/CATALOGUE_INTEGRATION.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate service and product catalogue record reference pairing records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: mark missing opaque identity. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (gateway path label used instead of product identity) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `service_ref; catalogue_ref; schema_revision`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `EXT139-GATEWAY-DOCS-INTEGRATION-CATALOGUE-INTEGRATION-MD` — **NotRun (proposed synthetic example)**: gateway path label used instead of product identity; expected: mark missing opaque identity.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

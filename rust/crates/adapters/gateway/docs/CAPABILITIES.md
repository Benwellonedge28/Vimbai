# Ownership

This file owns the proposed documentary boundary for gateway capability descriptor metadata and evidence. Exact master path: `rust/crates/adapters/gateway/docs/CAPABILITIES.md`.

Source: [RUST-GATEWAY-DESIGN.md](../RUST-GATEWAY-DESIGN.md) line 3141, SHA-256 `6216696d253daa5a6df5adfbac724f6c65a646280dc52813db046d364969b2f2`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own probing live services or granting capability, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `capability_ref; service_owner_ref; profile_revision; availability_report_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if capability listed but no availability report, mark declared only.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
gateway capability descriptor metadata and evidence source inventory
    ↓
rust/crates/adapters/gateway/docs/CAPABILITIES.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate gateway capability descriptor metadata and evidence records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: mark declared only. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (capability listed but no availability report) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `capability_ref; service_owner_ref; profile_revision; availability_report_ref_or_absent`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-GATEWAY-DOCS-CAPABILITIES-MD` — **NotRun (proposed synthetic example)**: capability listed but no availability report; expected: mark declared only.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

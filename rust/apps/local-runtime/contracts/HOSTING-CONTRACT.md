# Ownership

This file owns the proposed documentary boundary for local runtime declared hosting profile metadata. Exact master path: `rust/apps/local-runtime/contracts/HOSTING-CONTRACT.md`.

Source: [LOCAL-RUNTIME-DESIGN.md](../LOCAL-RUNTIME-DESIGN.md) line 2485, SHA-256 `25ac62c3c7fa48866133e0dc57823de419055e70a602a5b58b566e064489339b`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own starting local application or allocating resources, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `host_ref; profile_ref; interface_revision`; named absent states must remain distinct.
- Specific acceptance relation: if same profile label used for different host revision, retain separate host evidence.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
local runtime declared hosting profile metadata source inventory
    ↓
rust/apps/local-runtime/contracts/HOSTING-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate local runtime declared hosting profile metadata records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: retain separate host evidence. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (same profile label used for different host revision) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `host_ref; profile_ref; interface_revision`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-CONTRACTS-HOSTING-CONTRACT-MD` — **NotRun (proposed synthetic example)**: same profile label used for different host revision; expected: retain separate host evidence.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

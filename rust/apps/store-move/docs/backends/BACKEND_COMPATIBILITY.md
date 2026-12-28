# Ownership

This file owns the proposed documentary boundary for backend capability profile comparison metadata. Exact master path: `rust/apps/store-move/docs/backends/BACKEND_COMPATIBILITY.md`.

Source: [STORE-MOVE-DESIGN.md](../../STORE-MOVE-DESIGN.md) line 2731, SHA-256 `4201802cb1ccda8718bef866f898b71d12aad6ae4af51579b2923fe7753587ef`. Preview pin ad1ab92eba34d692aa4ab992876ee5d7a72c7b52 with 136, 138 and current 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own selecting or moving actual data, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `source_backend_ref; destination_backend_ref; comparison_report_ref; profile_revision`; named absent states must remain distinct.
- Specific acceptance relation: if backend pair differs from profile comparison evidence, flag mismatch.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
backend capability profile comparison metadata source inventory
    ↓
rust/apps/store-move/docs/backends/BACKEND_COMPATIBILITY.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate backend capability profile comparison metadata records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: flag mismatch. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (backend pair differs from profile comparison evidence) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `source_backend_ref; destination_backend_ref; comparison_report_ref; profile_revision`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `RUNTIME-HELD139-RUST-APPS-STORE-MOVE-DOCS-BACKENDS-BACKEND-COMPATIBILITY-MD` — **NotRun (proposed synthetic example)**: backend pair differs from profile comparison evidence; expected: flag mismatch.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

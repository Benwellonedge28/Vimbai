# Ownership

This file owns the proposed documentary boundary for Store Move reported source preservation evidence metadata. Exact master path: `rust/apps/store-move/contracts/SOURCE-RETENTION-CONTRACT.md`.

Source: [STORE-MOVE-DESIGN.md](../STORE-MOVE-DESIGN.md) line 2619, SHA-256 `4201802cb1ccda8718bef866f898b71d12aad6ae4af51579b2923fe7753587ef`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own deleting, changing or retaining live source records, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `source_ref; migration_ref; retention_report_ref_or_absent`; named absent states must remain distinct.
- Specific acceptance relation: if cutover report complete while retention evidence absent, mark source disposition unverified.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
Store Move reported source preservation evidence metadata source inventory
    ↓
rust/apps/store-move/contracts/SOURCE-RETENTION-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Store Move reported source preservation evidence metadata records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: mark source disposition unverified. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (cutover report complete while retention evidence absent) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `source_ref; migration_ref; retention_report_ref_or_absent`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-CONTRACTS-SOURCE-RETENTION-CONTRACT-MD` — **NotRun (proposed synthetic example)**: cutover report complete while retention evidence absent; expected: mark source disposition unverified.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

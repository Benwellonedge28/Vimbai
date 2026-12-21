# Ownership

This file owns the proposed documentary boundary for Store Move discrepancy report metadata association. Exact master path: `rust/apps/store-move/contracts/RECONCILIATION-CONTRACT.md`.

Source: [STORE-MOVE-DESIGN.md](../STORE-MOVE-DESIGN.md) line 2613, SHA-256 `dc4e104a75baee27b2a3e7db4b280379df0270c168b008f1d85b00106cd24cb6`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own changing data or reconciling live financial records, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `migration_ref; source_inventory_ref; destination_inventory_ref; discrepancy_report_ref`; named absent states must remain distinct.
- Specific acceptance relation: if source and destination counts match but discrepancy report missing, mark integrity unverified.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
Store Move discrepancy report metadata association source inventory
    ↓
rust/apps/store-move/contracts/RECONCILIATION-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Store Move discrepancy report metadata association records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: mark integrity unverified. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (source and destination counts match but discrepancy report missing) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `migration_ref; source_inventory_ref; destination_inventory_ref; discrepancy_report_ref`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-CONTRACTS-RECONCILIATION-CONTRACT-MD` — **NotRun (proposed synthetic example)**: source and destination counts match but discrepancy report missing; expected: mark integrity unverified.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

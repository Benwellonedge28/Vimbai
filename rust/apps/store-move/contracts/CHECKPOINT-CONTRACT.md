# Ownership

This file owns the proposed documentary boundary for Store Move checkpoint metadata lineage scoped to snapshot batch. Exact master path: `rust/apps/store-move/contracts/CHECKPOINT-CONTRACT.md`.

Source: [STORE-MOVE-DESIGN.md](../STORE-MOVE-DESIGN.md) line 2610, SHA-256 `4201802cb1ccda8718bef866f898b71d12aad6ae4af51579b2923fe7753587ef`. Preview merged main pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138 and 139 documentary overlays. This file is an inert design only.

# Does not own

This file does not own writing or resuming checkpoints, active configuration, actual authorization, credential handling, financial effects, network dispatch, deployment or live command execution. It never replaces the independently authoritative component.

# Invariants

- Required documentary fields: `migration_ref; source_snapshot_ref; batch_ref; checkpoint_report_ref`; named absent states must remain distinct.
- Specific acceptance relation: if checkpoint report cites different source snapshot, mark incompatible.
- Neither descriptive evidence nor a generated fixture establishes implementation or release qualification.

# Integration

```text
Store Move checkpoint metadata lineage scoped to snapshot batch source inventory
    ↓
rust/apps/store-move/contracts/CHECKPOINT-CONTRACT.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of separate Store Move checkpoint metadata lineage scoped to snapshot batch records; preserve source, scope, revision and provenance across partial review inventories. Do not report completeness when the inventory is truncated.

# Determinism

Given the same pinned metadata fields and fixture, the review yields the specified disposition: mark incompatible. Display order, repeated labels and machine-specific local paths must not alter the evidence identity.

# Resource safety

Review bounded synthetic or static descriptive records only; no live systems, credentials or actual network traffic. If scope cannot be reviewed within resource limits, retain explicit incomplete evidence rather than silently dropping a reference.

# Errors

Preserve the case-specific discrepancy (checkpoint report cites different source snapshot) as an attributable document review finding. Missing, malformed, stale and conflicting references are distinct; uncertainty cannot be promoted to success.

# Serialization

Use a proposed versioned documentary envelope containing `migration_ref; source_snapshot_ref; batch_ref; checkpoint_report_ref`, evidence revision and independent review disposition. Distinguish explicit absence, unknown and empty. Preserve opaque owner-qualified references and exact source lineage; this is not a live wire protocol or executable configuration.

# Testing

- `APPS140-CONTRACTS-CHECKPOINT-CONTRACT-MD` — **NotRun (proposed synthetic example)**: checkpoint report cites different source snapshot; expected: mark incompatible.
- Synthetic record round-trip preserves the named fields, source attribution and unverified state. No runtime tests have been performed.

Actual implementation or operational qualification is held until the appropriate owner contracts, governance review and separately executed test evidence are available.

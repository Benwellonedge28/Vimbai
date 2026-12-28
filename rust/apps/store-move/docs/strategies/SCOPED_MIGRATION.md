# Ownership

This file owns the proposed documentary boundary for scoped migration descriptor and selected scope evidence. Exact master path: `rust/apps/store-move/docs/strategies/SCOPED_MIGRATION.md`. Source: [STORE-MOVE-DESIGN.md](../../STORE-MOVE-DESIGN.md) line 2722, SHA-256 `4201802cb1ccda8718bef866f898b71d12aad6ae4af51579b2923fe7753587ef`. Main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138–142 overlays.

# Does not own

This file does not own extracting scoped records or changing access, active configuration, actual permission decisions, financial effects, real credential access, network dispatch, deployment or live command execution.

# Invariants

- Proposed documentary record fields: `ScopedPlanRef{migration_ref,source_scope_ref,destination_scope_ref,mapping_report_ref}`; explicit absent, unknown and conflicting evidence must remain distinct.
- Specific acceptance relation: if destination scope includes unrelated tenant reference, flag scope mismatch.
- Every cited report is attributable to its owner and exact input revision; no report alone implies an effect outside its scope.

# Integration

```text
scoped migration descriptor and selected scope evidence source inventory
    ↓
rust/apps/store-move/docs/strategies/SCOPED_MIGRATION.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the count of independent scoped migration descriptor and selected scope evidence records. Processing pages are bounded by available resources without silently truncating declared scope or changing references.

# Determinism

An identical versioned record and fixture yields the same classification: flag scope mismatch. Input revisions and ownership are retained separately from display labels and presentation order.

# Resource safety

Review synthetic metadata or pinned static definitions only; never retrieve private live payloads or secret values. Incomplete evidence inventories remain explicitly partial.

# Errors

The specific discrepancy (destination scope includes unrelated tenant reference) is an attributable review finding. Distinguish missing, stale, malformed and conflicting references; an unverified outcome is not a completed outcome.

# Serialization

Define a versioned documentary envelope containing `ScopedPlanRef{migration_ref,source_scope_ref,destination_scope_ref,mapping_report_ref}`, input revision and classification. Opaque identifiers must remain exact, absent versus empty distinct, and origin evidence immutable. No live protocol or active runtime configuration is introduced.

# Testing

- `APPS143-RUST-APPS-STORE-MOVE-DOCS-STRATEGIES-SCOPED-MIGRATION-MD` — **NotRun (proposed synthetic example)**: destination scope includes unrelated tenant reference; expected: flag scope mismatch.
- Synthetic round-trip retains all named fields, source attribution and unresolved classifications; no runtime operation takes place.

Implementation and operational qualification remain held until independent source-owner contracts, governance review and executed acceptance evidence are available.

# Ownership

This file owns the proposed documentary boundary for migration interruption-phase fixture coverage contract. Exact master path: `rust/apps/store-move/docs/verification/CRASH_RECOVERY_VERIFICATION.md`. Source: [STORE-MOVE-DESIGN.md](../../STORE-MOVE-DESIGN.md) line 2820, SHA-256 `dc4e104a75baee27b2a3e7db4b280379df0270c168b008f1d85b00106cd24cb6`. Main f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with 136, 138–142 overlays.

# Does not own

This file does not own crashing or resuming actual migrations, active configuration, actual permission decisions, financial effects, real credential access, network dispatch, deployment or live command execution.

# Invariants

- Proposed documentary record fields: `RecoveryCase{interruption_stage_ref,original_migration_ref,checkpoint_report_ref_or_absent,result_report_ref_or_absent}`; explicit absent, unknown and conflicting evidence must remain distinct.
- Specific acceptance relation: if fixture before transfer recovery result cited for after activation case, mark stage coverage mismatch.
- Every cited report is attributable to its owner and exact input revision; no report alone implies an effect outside its scope.

# Integration

```text
migration interruption-phase fixture coverage contract source inventory
    ↓
rust/apps/store-move/docs/verification/CRASH_RECOVERY_VERIFICATION.md documentary boundary
    ↓
independent owner design/evidence reviewer
```

# Scalability

No semantic limit is imposed on the count of independent migration interruption-phase fixture coverage contract records. Processing pages are bounded by available resources without silently truncating declared scope or changing references.

# Determinism

An identical versioned record and fixture yields the same classification: mark stage coverage mismatch. Input revisions and ownership are retained separately from display labels and presentation order.

# Resource safety

Review synthetic metadata or pinned static definitions only; never retrieve private live payloads or secret values. Incomplete evidence inventories remain explicitly partial.

# Errors

The specific discrepancy (fixture before transfer recovery result cited for after activation case) is an attributable review finding. Distinguish missing, stale, malformed and conflicting references; an unverified outcome is not a completed outcome.

# Serialization

Define a versioned documentary envelope containing `RecoveryCase{interruption_stage_ref,original_migration_ref,checkpoint_report_ref_or_absent,result_report_ref_or_absent}`, input revision and classification. Opaque identifiers must remain exact, absent versus empty distinct, and origin evidence immutable. No live protocol or active runtime configuration is introduced.

# Testing

- `APPS143-RUST-APPS-STORE-MOVE-DOCS-VERIFICATION-CRASH-RECOVERY-VERIFICATION-MD` — **NotRun (proposed synthetic example)**: fixture before transfer recovery result cited for after activation case; expected: mark stage coverage mismatch.
- Synthetic round-trip retains all named fields, source attribution and unresolved classifications; no runtime operation takes place.

Implementation and operational qualification remain held until independent source-owner contracts, governance review and executed acceptance evidence are available.

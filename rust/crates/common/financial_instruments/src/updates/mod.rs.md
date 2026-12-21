# Ownership

This file owns the updates module surface contract in Financial Instruments `updates`. Planned Rust target: `src/updates/mod.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 919. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 923; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `activation`, `change_set`, `conflict`, `delta`, `recovery`, `rollback`, `staging`, `update_manifest`, `update_package`, `verification`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Updates composition exposes scoped snapshot descriptors and observed result metadata; staged, qualified and observed activation outcomes remain independent, and no facade import creates a registry operation or financial effect. Exact direct child contracts: `activation.rs`, `change_set.rs`, `conflict.rs`, `delta.rs`, `recovery.rs`, `rollback.rs`, `staging.rs`, `update_manifest.rs`, `update_package.rs`, `verification.rs`. Direct child contracts: `activation.rs`, `change_set.rs`, `conflict.rs`, `delta.rs`, `recovery.rs`, `rollback.rs`, `staging.rs`, `update_manifest.rs`, `update_package.rs`, `verification.rs`.

# Integration

```text
Authorized versioned registry updates
   ↓
updates module surface
   ↓
Atomic readiness-gated activation
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid updates records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by scope/namespace, snapshot edition and stable scoped key. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate staged snapshot off live state; activate atomically and never reapply uncertain operation by new ID.

# Errors

Use typed SnapshotInvalid / ConflictingOverlay / CoverageMissing / ActivationBlocked outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `package_ref`, `base_ref`, `target_ref`, `manifest_ref`, `state`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Supply same-count S1 and S2 descriptors with differing expected underlying references and a separate unknown activation observation; assert S2 remains unqualified, unknown outcome remains distinct from successful activation, and no financial record is created.

See [D142-F](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-f) (NotRun). Keep same record count but substitute underlying; block activation and preserve old reader parity. Include one explicit violation of the file-level invariant and compare scoped outcomes.

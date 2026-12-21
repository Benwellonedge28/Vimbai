# Ownership

This file owns the recovery contract in Financial Instruments `updates`. Planned Rust target: `src/updates/recovery.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 929. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 933; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Resolve original operation and durable pointer, not apply again after reply loss. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: An already observed registry edition outcome is attributed only to its original update reference and does not imply new activation from missing reply metadata; preserve independent prior reader snapshot identities.

# Integration

```text
Authorized versioned registry updates
   ↓
recovery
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

File-specific proposed acceptance (NotRun): Read synthetic original record R1 whose outcome evidence is missing and different record R2 whose status is observed, then supply independently observed R1 evidence; assert prior R1 unknown, subsequent observation retains R1 identity, R2 is not substituted, and no new operation is requested.

See [D142-F](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-f) (NotRun). Keep same record count but substitute underlying; block activation and preserve old reader parity. Include one explicit violation of the file-level invariant and compare scoped outcomes.

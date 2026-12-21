# Ownership

This file owns the activation contract in Financial Instruments `updates`. Planned Rust target: `src/updates/activation.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 926. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 930; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Switch active pointer only after complete qualification and compatibility gates. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: A synthetic snapshot reference with the same row count as an earlier edition remains unqualified if its independently supplied underlying reference differs from the expected mapping; activation evidence is a registry descriptor, not any financial effect.

# Integration

```text
Authorized versioned registry updates
   ↓
activation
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

File-specific proposed acceptance (NotRun): Compare observations for staged snapshot S2 with two required rows and expected mapping M1 versus recorded M2, and qualified prior snapshot S1; assert ActivationBlocked and retained S1 as last qualified reader edition, with no position or ledger record generated.

See [D142-F](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-f) (NotRun). Keep same record count but substitute underlying; block activation and preserve old reader parity. Include one explicit violation of the file-level invariant and compare scoped outcomes.

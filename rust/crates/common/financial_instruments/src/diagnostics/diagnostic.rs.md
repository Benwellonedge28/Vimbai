# Ownership

This file owns the diagnostic contract in Financial Instruments `diagnostics`. Planned Rust target: `src/diagnostics/diagnostic.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 941. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 941; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Expose precisely scoped findings without private document data. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Diagnostic records identify the failing member and preserve other independently valid members.

# Integration

```text
Qualified registry and validation observations
   ↓
diagnostic
   ↓
Instrument readiness diagnostics
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid diagnostics records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by pinned source edition and deterministic fixture sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use isolated bounded datasets and record correctness before any timing claims.

# Errors

Use typed FixtureInvalid / MappingMismatch / CoverageMissing / NotRun outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `diagnostic_ref`, `scope`, `snapshot`, `kind`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): A two-member definition has one invalid currency; diagnostics identify only that member without marking the aggregate fully qualified.

See [D142-G](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-g) (NotRun). Compare exact qualified expected result with live test target; measure only after parity. Include one explicit violation of the file-level invariant and compare scoped outcomes.

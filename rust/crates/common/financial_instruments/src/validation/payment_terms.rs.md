# Ownership

This file owns the payment terms contract in Financial Instruments `validation`. Planned Rust target: `src/validation/payment_terms.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 872. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 872; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Verify exact units and requested basis, not performed payment. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Payment terms require matching currency and declared unit; never infer from issue price.

# Integration

```text
Versioned qualified fixtures and definitions
   ↓
payment terms
   ↓
Instrument validation gates
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid validation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by pinned source edition and deterministic fixture sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use isolated bounded datasets and record correctness before any timing claims.

# Errors

Use typed FixtureInvalid / MappingMismatch / CoverageMissing / NotRun outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `check_ref`, `definition_ref`, `scope`, `expected`, `observed`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): USD-denominated term conflicts with currency EUR on payment leg; mark mismatch rather than substitute currency.

See [D142-G](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-g) (NotRun). Compare exact qualified expected result with live test target; measure only after parity. Include one explicit violation of the file-level invariant and compare scoped outcomes.

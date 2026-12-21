<!-- Financial_Instruments validation report contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the validation report contract in Financial Instruments `validation`. Planned Rust target: `src/validation/validation_report.rs`. See pinned Financial Instruments design at source line 874. This is not an implemented target at the pin.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Distinguish Failed, Blocked and NotRun from Passed, and exact fixture reference. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Versioned qualified fixtures and definitions
   ↓
Financial_Instruments validation report contract
   ↓
Instrument validation gates
~~~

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

**Proposed; NotRun.** **Validation and reproducible benchmarking (NotRun).** Freeze approved fixture versions and compare indexed queries and historical scopes with reference outcome before measuring. Exercise overflow, variant incompatibility, ambiguous lookup and unknown maturity without substituting values. Run concurrent readers across approved edition switch; no reader mixes source vintages. Verify the validation report result tracks its own scoped evidence; an unavailable owner result stays unresolved.

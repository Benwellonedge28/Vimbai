# Ownership

This file owns the search contract in Financial Instruments `discovery`. Planned Rust target: `src/discovery/search.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 857. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 857; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Page scoped authorized results with snapshot binding and coverage. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Search results preserve distinct scoped IDs even with identical matched text.

# Integration

```text
Pinned instrument registry snapshot
   ↓
search
   ↓
Authorized descriptive lookups
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid discovery records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by effective and recorded cutoff, then action identity and applicable listing. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded query/transition steps; preserve historical editions and scope at resumption.

# Errors

Use typed InvalidTransition / AmbiguousIdentifier / CursorInvalid / OutsideCoverage outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `namespace`, `query`, `filters`, `snapshot_ref`, `cursor`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): Two eligible records have alias X but different issuer IDs; return both without selecting one as canonical.

See [D142-D](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-d) (NotRun). Choose both historical and current cutoff after an action, verify announcement and applied status distinct. Include one explicit violation of the file-level invariant and compare scoped outcomes.

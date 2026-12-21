# Ownership

This file owns the tender offer contract in Financial Instruments `corporate_actions`. Planned Rust target: `src/corporate_actions/tender_offer.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 817. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 817; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Record independently confirmed terms and applicable dates, not advice or acceptance. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: An offer and independent acceptance record retain distinct effective windows.

# Integration

```text
Approved issuer/venue action evidence
   ↓
tender offer
   ↓
Instrument corporate-action terms
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid corporate actions records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by effective and recorded cutoff, then action identity and applicable listing. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded query/transition steps; preserve historical editions and scope at resumption.

# Errors

Use typed InvalidTransition / AmbiguousIdentifier / CursorInvalid / OutsideCoverage outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `action_ref`, `instrument_id`, `dates`, `terms_rev`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): An offer valid days 1–5 has no acceptance evidence; query day 3 and show open description but no accepted quantity.

See [D142-D](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-d) (NotRun). Choose both historical and current cutoff after an action, verify announcement and applied status distinct. Include one explicit violation of the file-level invariant and compare scoped outcomes.

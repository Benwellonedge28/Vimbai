<!-- Financial_Instruments action definition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the action definition contract in Financial Instruments `corporate_actions`. Planned Rust target: `src/corporate_actions/action_definition.rs`. See pinned Financial Instruments design at source line 807. This is not an implemented target at the pin.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Version authorized affected class, eligible dates and terms, not execute. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Approved issuer/venue action evidence
   ↓
Financial_Instruments action definition contract
   ↓
Instrument corporate-action terms
~~~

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

**Proposed; NotRun.** **Corporate actions and bitemporal discovery (NotRun).** An approved 2-for-1 split is announced but not applied. Keep approved terms and original instrument edition visible; no register quantity changes. After an independently confirmed versioned action, preserve the historical cutoff and retain separate effective status. Identical display symbols from different scopes remain discoverable as separate candidates. Verify the action definition result tracks its own scoped evidence; an unavailable owner result stays unresolved.

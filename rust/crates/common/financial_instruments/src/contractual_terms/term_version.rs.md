<!-- Financial_Instruments term version contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the term version contract in Financial Instruments `contractual_terms`. Planned Rust target: `src/contractual_terms/term_version.rs`. See pinned Financial Instruments design at source line 645. This is not an implemented target at the pin.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Retain original and effective successor with applicability. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Approved contracts, issuer and Calendar data
   ↓
Financial_Instruments term version contract
   ↓
Versioned terms reference
~~~

# Scalability

No semantic limit is imposed on valid contractual terms records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by contract edition, payment role and exact dated leg order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use checked Common arithmetic and approved Calendar references; preserve mismatched or unavailable owner terms explicitly.

# Errors

Use typed UnsupportedConvention / MissingTerms / CurrencyMismatch / ConditionUnconfirmed outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `term_ref`, `instrument_id`, `edition`, `unit`, `calendar_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Exact terms without financial effects (NotRun).** A floating-rate issue has exact USD1,000 face amount, authorized index+edition, quarterly reset and explicit day-count basis. With index evidence unavailable, leave rate observation unavailable, not fixed or zero. A contracted USD30 coupon is due/eligible only under approved terms, not paid or posted. A separate notional figure must not substitute face principal or custody. Verify the term version result tracks its own scoped evidence; an unavailable owner result stays unresolved.

<!-- Financial_Instruments real estate investment trust contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the real estate investment trust contract in Financial Instruments `instruments/funds`. Planned Rust target: `src/instruments/funds/real_estate_investment_trust.rs`. See pinned Financial Instruments design at source line 572. This is not an implemented target at the pin.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Bind appropriate class, legal issuer reference and rights; not direct asset ownership. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Authorized fund and class owners
   ↓
Financial_Instruments real estate investment trust contract
   ↓
Fund instrument descriptors
~~~

# Scalability

No semantic limit is imposed on valid instruments/funds records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by instrument family, issue/class and applicable approved term revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded descriptor inputs and no external operational side effects, credentials or funds operations.

# Errors

Use typed UnsupportedFamily / UnqualifiedUnderlying / StaleTerms / UnavailableEvidence outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `fund_ref`, `class_ref`, `unit`, `terms_rev`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Instrument families are reference-only (NotRun).** For a convertible with qualified USD100 face amount and reviewed conversion ratio of two target units per eligible component, model the dated right and linked target. No applied conversion, target holding, payment or Ledger receipt arises from a definition. A tokenized representation references qualified legal instrument identity but never stores keys or builds transactions. Verify the real estate investment trust result tracks its own scoped evidence; an unavailable owner result stays unresolved.

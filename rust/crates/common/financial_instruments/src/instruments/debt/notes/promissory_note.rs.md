<!-- Financial_Instruments promissory note contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the promissory note contract in Financial Instruments `instruments/debt/notes`. Planned Rust target: `src/instruments/debt/notes/promissory_note.rs`. See pinned Financial Instruments design at source line 484. This is not an implemented target at the pin.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use qualified obligation terms and maker identity, no discharge decision. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Approved note issuer and terms
   ↓
Financial_Instruments promissory note contract
   ↓
Note descriptors
~~~

# Scalability

No semantic limit is imposed on valid instruments/debt/notes records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by instrument family, issue/class and applicable approved term revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded descriptor inputs and no external operational side effects, credentials or funds operations.

# Errors

Use typed UnsupportedFamily / UnqualifiedUnderlying / StaleTerms / UnavailableEvidence outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `instrument_id`, `issue_ref`, `amount_currency`, `term_rev`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Instrument families are reference-only (NotRun).** For a convertible with qualified USD100 face amount and reviewed conversion ratio of two target units per eligible component, model the dated right and linked target. No applied conversion, target holding, payment or Ledger receipt arises from a definition. A tokenized representation references qualified legal instrument identity but never stores keys or builds transactions. Verify the promissory note result tracks its own scoped evidence; an unavailable owner result stays unresolved.

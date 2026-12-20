<!-- Financial_Instruments classification mapping contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the classification mapping contract in Financial Instruments `classification`. Planned Rust target: `src/classification/classification_mapping.rs`. See pinned Financial Instruments design at source line 397. This is not an implemented target at the pin.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Preserve authority and varying classification meanings; unmapped does not imply equity. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Qualified registry terms and taxonomy
   ↓
Financial_Instruments classification mapping contract
   ↓
Instrument classification inputs
~~~

# Scalability

No semantic limit is imposed on valid classification records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by qualified issuer namespace, effective edition and stable issue/class ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate bounded exact metadata and scope before entering a registry; do not guess maps or duplicate source records.

# Errors

Use typed IdentityCollision / UnknownNamespace / IssuerMismatch / UnsupportedType outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `classification_ref`, `instrument_id`, `edition`, `basis`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Issuer, class and independent venue identity (NotRun).** Two authorized issuers use the same class label, and a venue reuses ticker X in a later effective interval. Keep exact issue/issuer/class/venue and historical cutoff distinct. Preserve existing Equity class behavior, including its limited vocabulary and Book-scoped classes without company field; any new qualified issuer mapping must reject ambiguity rather than guess. Verify the classification mapping result tracks its own scoped evidence; an unavailable owner result stays unresolved.

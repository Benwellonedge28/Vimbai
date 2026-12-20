<!-- Financial_Instruments tranche definition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the tranche definition contract in Financial Instruments `issuance`. Planned Rust target: `src/issuance/tranche_definition.rs`. See pinned Financial Instruments design at source line 772. This is not an implemented target at the pin.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Preserve distinct tranche instrument and hierarchy weight or unit without claiming ownership. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Approved issuer/programme documents
   ↓
Financial_Instruments tranche definition contract
   ↓
Instrument issuance definitions
~~~

# Scalability

No semantic limit is imposed on valid issuance records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by qualified issuer namespace, effective edition and stable issue/class ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate bounded exact metadata and scope before entering a registry; do not guess maps or duplicate source records.

# Errors

Use typed IdentityCollision / UnknownNamespace / IssuerMismatch / UnsupportedType outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `issuer_ref`, `programme_ref`, `issue_ref`, `class_ref`, `terms_rev`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Issuer, class and independent venue identity (NotRun).** Two authorized issuers use the same class label, and a venue reuses ticker X in a later effective interval. Keep exact issue/issuer/class/venue and historical cutoff distinct. Preserve existing Equity class behavior, including its limited vocabulary and Book-scoped classes without company field; any new qualified issuer mapping must reject ambiguity rather than guess. Verify the tranche definition result tracks its own scoped evidence; an unavailable owner result stays unresolved.

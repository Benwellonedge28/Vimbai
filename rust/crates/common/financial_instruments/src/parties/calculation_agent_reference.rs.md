<!-- Financial_Instruments calculation agent reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the calculation agent reference contract in Financial Instruments `parties`. Planned Rust target: `src/parties/calculation_agent_reference.rs`. See pinned Financial Instruments design at source line 697. This is not an implemented target at the pin.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Resolve authorized agent and calculation scope, not its numeric output. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Approved issuer and qualified intermediaries
   ↓
Financial_Instruments calculation agent reference contract
   ↓
Instrument party roles
~~~

# Scalability

No semantic limit is imposed on valid parties records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by qualified issuer namespace, effective edition and stable issue/class ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate bounded exact metadata and scope before entering a registry; do not guess maps or duplicate source records.

# Errors

Use typed IdentityCollision / UnknownNamespace / IssuerMismatch / UnsupportedType outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `party_ref`, `capacity`, `role`, `scope`, `validity`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Issuer, class and independent venue identity (NotRun).** Two authorized issuers use the same class label, and a venue reuses ticker X in a later effective interval. Keep exact issue/issuer/class/venue and historical cutoff distinct. Preserve existing Equity class behavior, including its limited vocabulary and Book-scoped classes without company field; any new qualified issuer mapping must reject ambiguity rather than guess. Verify the calculation agent reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.

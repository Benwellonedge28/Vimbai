<!-- Financial_Instruments graph validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the graph validation contract in Financial Instruments `relationships`. Planned Rust target: `src/relationships/graph_validation.rs`. See pinned Financial Instruments design at source line 831. This is not an implemented target at the pin.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Check allowed types, scope, cycles and missing references. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Qualified registry and term links
   ↓
Financial_Instruments graph validation contract
   ↓
Instrument relationship graph
~~~

# Scalability

No semantic limit is imposed on valid relationships records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by qualified issuer namespace, effective edition and stable issue/class ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate bounded exact metadata and scope before entering a registry; do not guess maps or duplicate source records.

# Errors

Use typed IdentityCollision / UnknownNamespace / IssuerMismatch / UnsupportedType outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `parent_ref`, `child_ref`, `relationship`, `edition`, `validity`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Issuer, class and independent venue identity (NotRun).** Two authorized issuers use the same class label, and a venue reuses ticker X in a later effective interval. Keep exact issue/issuer/class/venue and historical cutoff distinct. Preserve existing Equity class behavior, including its limited vocabulary and Book-scoped classes without company field; any new qualified issuer mapping must reject ambiguity rather than guess. Verify the graph validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.

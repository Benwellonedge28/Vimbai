<!-- Predecessor scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the predecessor contract in Financial Instruments `relationships`. The pinned owner design declares `src/relationships/predecessor.rs` at line 830.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Link earlier qualified issue/version with relationship semantics. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Qualified registry and term links
   ↓
Predecessor scoped evidence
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

**Proposed; NotRun.** Observed record P precedes S under an explicitly versioned relationship. A bare display-name match without P's identity is unresolved and does not replace first edition.

# Ownership

This file owns the underlying contract in Financial Instruments `relationships`. Planned Rust target: `src/relationships/underlying.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 832. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 832; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Bind eligible underlying type distinct from parent issuance. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Store underlying relationship to the exact target edition, not a ticker label.

# Integration

```text
Qualified registry and term links
   ↓
underlying
   ↓
Instrument relationship graph
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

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

File-specific acceptance (NotRun): A relationship names X edition 1 while registry offers X edition 2; keep unresolved reference rather than replace.

See [D142-A](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-a) (NotRun). Substitute a same-name issuer or ticker on another venue; no same-instrument qualification without valid source mapping. Include one explicit violation of the file-level invariant and compare scoped outcomes.

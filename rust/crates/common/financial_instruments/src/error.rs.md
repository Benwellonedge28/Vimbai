# Ownership

This file owns the error contract in Financial Instruments `src`. Planned Rust target: `src/error.rs`. See pinned [Financial Instruments design](../FINANCIAL-INSTRUMENTS.md) at source line 327. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../FINANCIAL-INSTRUMENTS.md) at source line 327; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Separate unsupported profile, absent evidence, collision, scope mismatch and incompatible versions. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Keep missing reference and conflicting reference distinguishable through serialization.

# Integration

```text
Scoped registry consumers
   ↓
error
   ↓
Financial Instruments value and reference ports
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid src records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by qualified issuer namespace, effective edition and stable issue/class ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate bounded exact metadata and scope before entering a registry; do not guess maps or duplicate source records.

# Errors

Use typed IdentityCollision / UnknownNamespace / IssuerMismatch / UnsupportedType outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `definition_ref`, `scope`, `edition`, `capability`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): Feed missing issue ID and duplicated ambiguous issue ID; observe two distinct typed error values.

See [D142-A](../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-a) (NotRun). Substitute a same-name issuer or ticker on another venue; no same-instrument qualification without valid source mapping. Include one explicit violation of the file-level invariant and compare scoped outcomes.

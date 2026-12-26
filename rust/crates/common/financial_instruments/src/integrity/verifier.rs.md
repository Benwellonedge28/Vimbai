# Ownership

This file owns the verifier contract in Financial Instruments `integrity`. Planned Rust target: `src/integrity/verifier.rs`. See pinned [Financial Instruments design](../../FINANCIAL-INSTRUMENTS.md) at source line 898. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../../FINANCIAL-INSTRUMENTS.md) at source line 898; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Use existing established library and policy for qualified source verification without cryptanalytic work. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Read-side imported result metadata preserves observed owner grade and source instrument reference without performing verification.

# Integration

```text
Authorized artifacts and approved verifier
   ↓
verifier
   ↓
Instrument artifact integrity results
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid integrity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by approved source, exact field, wire profile and edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established safe parsers/verifiers with bounded resource policy. Minimize private metadata and avoid external execution.

# Errors

Use typed UnsupportedSchema / InvalidIdentifier / UnqualifiedSource / AuthorityMismatch outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `artifact_ref`, `digest_ref`, `signature_ref`, `canonical_profile`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Fixture two instrument descriptors share external result caption but one grade unavailable; display both source references and distinct grades.

See [D142-E](../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-e) (NotRun). Check structurally valid input with mismatched verified registry identity; retain legacy results independently. Include one explicit violation of the file-level invariant and compare scoped outcomes.

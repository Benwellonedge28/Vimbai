# Ownership

This file owns the group contract in Financial Instruments `standards/cfi`. Planned Rust target: `src/standards/cfi/group.rs`. See pinned [Financial Instruments design](../../../FINANCIAL-INSTRUMENTS.md) at source line 368. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../../FINANCIAL-INSTRUMENTS.md) at source line 368; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Require eligible category/group combination from qualified edition. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Group code must be interpreted under an explicit category and dataset edition.

# Integration

```text
Approved classification profile data
   ↓
group
   ↓
CFI structural mapping
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid standards/cfi records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by approved source, exact field, wire profile and edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established safe parsers/verifiers with bounded resource policy. Minimize private metadata and avoid external execution.

# Errors

Use typed UnsupportedSchema / InvalidIdentifier / UnqualifiedSource / AuthorityMismatch outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `profile_ref`, `edition`, `code`, `source_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): A group token shared across categories A and B without category input produces ambiguous qualification.

See [D142-E](../../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-e) (NotRun). Check structurally valid input with mismatched verified registry identity; retain legacy results independently. Include one explicit violation of the file-level invariant and compare scoped outcomes.

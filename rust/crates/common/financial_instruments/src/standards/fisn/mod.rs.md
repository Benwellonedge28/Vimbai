# Ownership

This file owns the standards / fisn module surface contract in Financial Instruments `standards/fisn`. Planned Rust target: `src/standards/fisn/mod.rs`. See pinned [Financial Instruments design](../../../FINANCIAL-INSTRUMENTS.md) at source line 372. This is not an implemented target at the pin.


Exact planned placement: [pinned master](../../../FINANCIAL-INSTRUMENTS.md) at source line 372; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `short_name`, `validation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Display label and issuer name component are metadata; neither establishes instrument identity. Explicit child contracts: `short_name.rs`, `validation.rs`.

# Integration

```text
Approved short-name profile
   ↓
standards / fisn module surface
   ↓
Instrument name projection
```

Use independently approved inputs at pinned versions; qualified definitions carry no transaction, privilege or portfolio effect.

# Scalability

No semantic limit is imposed on valid standards/fisn records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by approved source, exact field, wire profile and edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established safe parsers/verifiers with bounded resource policy. Minimize private metadata and avoid external execution.

# Errors

Use typed UnsupportedSchema / InvalidIdentifier / UnqualifiedSource / AuthorityMismatch outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `short_name`, `profile`, `edition`, `source_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific acceptance (NotRun): Two instrument references share display short name yet issuer components differ; retain two distinct records.

See [D142-E](../../../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-e) (NotRun). Check structurally valid input with mismatched verified registry identity; retain legacy results independently. Include one explicit violation of the file-level invariant and compare scoped outcomes.

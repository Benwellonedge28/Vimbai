# Ownership

This file owns the investment-specific design for holding and independent title/entitlement references. Exact proposed owner-local path: rust/crates/domains/investment/docs/OWNERSHIP_INTEGRATION.md. Pinned master source: rust/crates/domains/investment/INVESTMENT-DESIGN.md:1215 (ad1ab92eba34d692aa4ab992876ee5d7a72c7b52). This is a design contract, not an assertion of existing runtime behavior. Preserve independent investment domain record identities and authoritative dependencies.

# Does not own

This file does not own Common exact monetary primitives, pure Calculations methods, Accounting treatment, Ledger Core validation or Ledger Services durable posting and independent receipt qualification. It does not own Access Control, actual permissions, legal determinations, personal-data disclosures, external payments or trade execution. Existing authoritative owners remain distinct.

# Invariants

- An investment position is not proof of legal ownership or voting control.
- Bind every domain record to its stable identity, declared Book/owner scope, exact source revision, and applicable observation cut. Unknown or contradictory evidence remains distinguishable, never default success.
- Domain records, externally supplied evidence and durable owner effects remain independently identifiable; no document presence or proposal establishes implementation acceptance.

# Integration

```text
investment source records and independently supplied canonical owner references
   ↓
ownership integration documentary contract
   ↓
investment scoped consumer and independent downstream owner
```

Owner-local output is a typed reference or explicitly unresolved projection, not a financial posting or authority decision.

# Scalability

No semantic limit is imposed on eligible investment records or revisions. Page by scoped stable identity and immutable cut within configured resource budgets. Record explicit continuation and incomplete coverage rather than changing financial semantics or silently truncating results.

# Determinism

Freeze scoped identity, original source revision and observation cut. Equivalent input references produce equivalent ownership integration descriptions regardless of input order; conflicting revisions stay distinct rather than selecting by wall clock or display label.

# Resource safety

Use Safe Rust and bounded read-side resources for later implementation. Preserve exact Common values and reference provenance, minimize classified contents, keep credentials and underlying protected evidence out of this record, and release resources on cancellation. Do not perform financial or external actions here.

# Errors

Distinguish malformed typed reference, mismatched scope or currency, missing source evidence, conflicting revision, unavailable result and interrupted/incomplete coverage. Preserve original operation identity; never turn unknown into settlement, permission, report completeness or posting.

# Serialization

Logical record-view fields: holding ref, owner/rights ref, instrument ref, separate scope. These describe responsibilities rather than a new approved wire schema. Use canonical typed owner references and versioned envelopes; distinguish absent, explicit zero, unknown and withheld values. Preserve historical predecessors and reject ambiguity without inventing a default.

# Testing

Proposed isolated investment/ownership_integration fixture (NotRun): Same economic position with different independent ownership records remains distinct. Also assert that an interrupted read maintains explicit incomplete coverage and replay of the same source revision cannot create duplicate observations. Static documentary review does not qualify implementation, actual financial actions or hosted CI.

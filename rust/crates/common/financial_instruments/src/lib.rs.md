# Ownership

This file owns the lib contract in Financial Instruments `src`. Planned Rust target: `src/lib.rs`. See pinned [Financial Instruments design](../FINANCIAL-INSTRUMENTS.md) at source line 322. This is not an implemented target at the pin.

Exact planned placement: [pinned master](../FINANCIAL-INSTRUMENTS.md) at source line 326; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own portfolio positions, market data, valuation mathematics, Accounting classification or recognition, Ledger posting, legal determinations, order execution or custody. Use independent owners for outcomes.

# Invariants

Expose pure consumer-independent type and registry APIs; no trade execution, custody, balance, posting or live connections on initialization. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

Reconciliation rule: Public crate facade composes declared instrument definitions, reference registry and editioned query boundaries without treating display aliases or import as evidence of issuer identity or market operations. Exact direct child contracts: `cash_flow_terms/mod.rs`, `classification/mod.rs`, `collateral_terms/mod.rs`, `compatibility/mod.rs`, `contractual_terms/mod.rs`, `corporate_actions/mod.rs`, `covenants/mod.rs`, `definition/mod.rs`, `diagnostics/mod.rs`, `discovery/mod.rs`, `error.rs`, `historical/mod.rs`, `identity/mod.rs`, `instruments/mod.rs`, `integrity/mod.rs`, `interoperability/mod.rs`, `issuance/mod.rs`, `jurisdiction/mod.rs`, `lifecycle/mod.rs`, `markets/mod.rs`, `maturity/mod.rs`, `obligations/mod.rs`, `parties/mod.rs`, `provenance/mod.rs`, `registry/mod.rs`, `relationships/mod.rs`, `rights/mod.rs`, `standards/mod.rs`, `underlying/mod.rs`, `updates/mod.rs`, `validation/mod.rs`. Named direct root contracts: `cash_flow_terms/mod.rs`, `classification/mod.rs`, `collateral_terms/mod.rs`, `compatibility/mod.rs`, `contractual_terms/mod.rs`, `corporate_actions/mod.rs`, `covenants/mod.rs`, `definition/mod.rs`, `diagnostics/mod.rs`, `discovery/mod.rs`, `error.rs`, `historical/mod.rs`, `identity/mod.rs`, `instruments/mod.rs`, `integrity/mod.rs`, `interoperability/mod.rs`, `issuance/mod.rs`, `jurisdiction/mod.rs`, `lifecycle/mod.rs`, `markets/mod.rs`, `maturity/mod.rs`, `obligations/mod.rs`, `parties/mod.rs`, `provenance/mod.rs`, `registry/mod.rs`, `relationships/mod.rs`, `rights/mod.rs`, `standards/mod.rs`, `underlying/mod.rs`, `updates/mod.rs`, `validation/mod.rs`.

# Integration

```text
Scoped registry consumers
   ↓
lib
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

File-specific proposed acceptance (NotRun): Two synthetic issuer records A and B have same labelled class and distinct scoped stable IDs; query for A with explicit edition returns only A, label alone is ambiguous, and initialization has no live provider, trade, position or ledger effect.

See [D142-A](../FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-a) (NotRun). Substitute a same-name issuer or ticker on another venue; no same-instrument qualification without valid source mapping. Include one explicit violation of the file-level invariant and compare scoped outcomes.

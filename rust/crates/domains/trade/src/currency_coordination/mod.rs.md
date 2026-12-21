# Ownership

This file owns the currency coordination family interface, exact direct owner-local child references and documentary composition. Individual child semantics remain with their specified modules. The exact planned Trade entry `src/currency_coordination/mod.rs` appears in the pinned [Trade master](../../TRADE-DESIGN.md#L1549) at line 1549. This is a proposed design contract, not an executable operation.

Exact owner-local direct design contracts (structural coverage only):

- [`rust/crates/domains/trade/src/currency_coordination/transaction_currency.rs.md`](transaction_currency.rs.md)
- [`rust/crates/domains/trade/src/currency_coordination/invoice_currency.rs.md`](invoice_currency.rs.md)
- [`rust/crates/domains/trade/src/currency_coordination/settlement_currency.rs.md`](settlement_currency.rs.md)
- [`rust/crates/domains/trade/src/currency_coordination/customs_currency.rs.md`](customs_currency.rs.md)
- [`rust/crates/domains/trade/src/currency_coordination/functional_currency_reference.rs.md`](functional_currency_reference.rs.md)
- [`rust/crates/domains/trade/src/currency_coordination/exchange_rate_reference.rs.md`](exchange_rate_reference.rs.md)
- [`rust/crates/domains/trade/src/currency_coordination/conversion_request.rs.md`](conversion_request.rs.md)
- [`rust/crates/domains/trade/src/currency_coordination/exposure_reference.rs.md`](exposure_reference.rs.md)
- [`rust/crates/domains/trade/src/currency_coordination/reconciliation.rs.md`](reconciliation.rs.md)

# Does not own

This file does not own the underlying mutation or decision of Common, Calculations and Accounting. It does not issue payments, authorise clearance, adjudicate claims, perform accounting recognition, implement money arithmetic, or infer external effect from an opaque reference.

# Invariants

Retain the original scoped Trade record and owner reference, effective revision and observed outcome as separate facts. Omit only the declared direct child rust/crates/domains/trade/src/currency_coordination/reconciliation.rs.md from a fixture of 9 exact child references. The family must identify that missing child and remain incomplete; restoring the same descriptor establishes structural closure only. Treat unknown or contradicted evidence as unresolved; don't overwrite an earlier observation with a later unrelated result.

# Integration

```text
scoped Trade record, exact source revision and supplied Common, Calculations and Accounting evidence
    ↓
currency_coordination/mod.rs documentary coordination interface
    ↓
Trade consumer's referenced, incomplete or qualified observation
```

Use a typed scope containing Book/tenant, trade/event identity, source record identity, source owner and version; return a documented evidence reference and completeness/discrepancy result rather than perform external actions. For monetary or quantity values, retain Common-owned currency/unit and exact typed values. The referenced owner remains the authority.

# Scalability

No semantic limit is imposed on legitimate currency_coordination/mod.rs records. Process bounded pages, maintain original identifiers, and mark incomplete batches with stable continuation. No silent truncation or fixed global business limit.

# Determinism

Same scoped input, evidence revision and cutoff yield the same documented correspondence or unresolved result. Sort identity sets canonically; preserve semantic sequence and original source values. External observations require captured source and time, never ambient guesses.

# Resource safety

Use Safe Rust for eventual source implementation, bounded fixture memory and cooperative cancellation; no real instrument, provider call, protected payload or transaction is required for this isolated mock comparison. Release temporary fixture state; interruption cannot qualify a partially observed result.

# Errors

Distinguish missing required observation, scope mismatch, incompatible evidence revision, conflicting source results and exhausted resource budget. Return the affected scoped ID and explicit incomplete/unsupported state; don't silently resolve a conflict or synthesize authority.

# Serialization

Use versioned typed references and presence indicators; exact source IDs and revision, owner ID, scoped subject, observation status, source time and evidence reference survive round trips. Currency/quantity fields use canonical Common representation when applicable; zero, explicit null, invalid and unknown are distinct. Avoid embedding credentials, private documents or arbitrary provider response bodies.

# Testing

**Proposed; NotRun.** TRADE144-currency_coordination-mod: Omit only the declared direct child rust/crates/domains/trade/src/currency_coordination/reconciliation.rs.md from a fixture of 9 exact child references. The family must identify that missing child and remain incomplete; restoring the same descriptor establishes structural closure only. Repeat with identical scoped inputs and pinned evidence; compare exact semantic result, explicit missing evidence and retained original identity. No runtime acceptance, real external operation or owner approval is claimed.

# trade_finance.rs design contract

**Contract:** TRUST9-059 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/trade_finance.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Link immutable instrument, shipment, obligation and observed settlement refs from applicable owners; don't issue payment or credit.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TradeFinanceSourceMismatch blocks settlement claim. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-059-A1

Valid shipping proof for unrelated instrument with same value does not satisfy evidence. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Trade instrument settlement evidence coverage

### Ownership

This file owns proof projection joining an instrument installment to matched bank evidence.

### Does not own

This file does not own trade execution, bank transfer, instrument issue authority or postings.

### Invariants

Legacy settle_instrument updates paid without reading bank evidence. For a qualified view match exact instrument/counterparty and installment to independent owner application, not a company label. Distinguish presented documents, verified partial application and complete settlement; a guarantee or fee estimation is not a receipt.

### Integration

~~~text
Instrument edition and matched owner evidence
   ↓
Trade instrument settlement evidence coverage
   ↓
Finance risk and reconciliation views
~~~

### Scalability

Maintain coverage per amount and instrument at fixed as-of cut.

### Determinism

Pin obligation, currency, installment and receipt keys; ordering of transport delivery cannot change approved state.

### Resource safety

Use exact Money and retain unresolved evidence without initiating collection or changing external balances.

### Errors

SettlementUnverified, CounterpartyMismatch, CurrencyMismatch.

### Serialization

Instrument/version and installment IDs, currency, observed and applied amounts, receipt lineage.

### Testing

**Proposed; NotRun.** Legacy USD 100 paid without a matched receipt stays unverified. USD 40 applied to the right installment leaves USD 60 unresolved; wrong-instrument receipt has no effect.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/trade_finance.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/finance/FINANCE-DESIGN.md` line 992; direct owner-local child documentation verified: arrangement.rs, arrangement_registry.rs, instrument_reference.rs, trade_context.rs, counterparty_binding.rs, provider_binding.rs, terms.rs, instruments/mod.rs, evaluation/mod.rs, documentation/mod.rs, conditions/mod.rs, lifecycle/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Trade finance root preserves instrument, documentation, conditions and lifecycle reference metadata with distinct observed and independently verified owner statuses; never treats labels as payment evidence.

Proposed acceptance (NotRun): Instrument I1 is labelled paid without independent evidence; I2 links a supplied receipt reference. View retains legacy label and unresolved coverage on I1, separate receipt-linked I2, no transaction.

Named existing case: `rust/crates/domains/finance/FINANCE-ACCEPTANCE-166.md#f03` (NotRun).

### Ownership

This file owns the trade finance module surface contract for Finance `trade_finance`. The planned target `src/trade_finance/mod.rs` appears in the [pinned master](../FINANCE-DESIGN.md) at source line 992.

### Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

### Invariants

A finance plan cannot move money; recording a proposed refinancing, fee or arrangement does not settle an obligation. Qualified observations require independently scoped receipts. Expose only the mapped local interfaces: `arrangement.rs`, `arrangement_registry.rs`, `conditions/`, `counterparty_binding.rs`, `documentation/`, `evaluation/`, `instrument_reference.rs`, `instruments/`, `lifecycle/`, `provider_binding.rs`, `terms.rs`, `trade_context.rs`. Importing the module makes no provider call and records no financial effect. Keep the [existing flat module](trade_finance.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved financing terms and verified external records
   ↓
trade finance module surface
   ↓
Finance scenario review and Treasury observations
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

### Scalability

No semantic limit is imposed on eligible trade finance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `TermsIncomplete`, `ReceiptUnverified`, `IncompatibleCurrency`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `financing_edition`, `term_window`, `cash_flow_ref`, `settlement_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [F03](../FINANCE-ACCEPTANCE-166.md#f03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

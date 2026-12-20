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

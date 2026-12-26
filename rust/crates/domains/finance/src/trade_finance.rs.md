# trade_finance.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Trade finance instruments.

| Rule | Where it is tested |
| --- | --- |
| An amount that cannot be read is an error; it gave a fee of zero and a low risk before | Not tested in this file; `amount_on` itself is tested in the database part |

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/finance/src/trade_finance.rs` to the master-planned future façade `rust/crates/domains/finance/src/trade_finance/mod.rs` (master `rust/crates/domains/finance/FINANCE-DESIGN.md:992`). The current flat module remains the single active implementation. Current source SHA-256: `06290f27751dfe8025396f5cf8efd098595185f3496c6f57e866d4b5319a40ad`, predecessor design SHA-256: `4459fd831ed81dcf1e3221b07ac485626be3967385a778c705bb2c9c6da6d754`. The current owner contract describes: Link immutable instrument, shipment, obligation and observed settlement refs from applicable owners; don't issue payment or credit.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 7 of 7 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `trade_finance.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_instrument` (L93), `list_instruments` (L135), `present_documents` (L175), `settle_instrument` (L191).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
trade_finance flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`arrangement.rs.md`](trade_finance/arrangement.rs.md) (SHA-256 `e4c4089d41fe4b23b383f0b53d724e65f7afdf6b3ad975ff5cb856b0d62a21a0`).
- [`arrangement_registry.rs.md`](trade_finance/arrangement_registry.rs.md) (SHA-256 `4dbd81336bc208f14a82eadcd897f21e94ee5cd09a59000076fa466cfe599ed5`).
- [`instrument_reference.rs.md`](trade_finance/instrument_reference.rs.md) (SHA-256 `9ad1aa656f01d22e4de61015ebfedd54032156a317316217abf61fd5de38c74f`).
- [`trade_context.rs.md`](trade_finance/trade_context.rs.md) (SHA-256 `65621a14428ef376800fea5d557a080f698d93b8b19b4503c6174aa1ddd7a1e1`).
- [`counterparty_binding.rs.md`](trade_finance/counterparty_binding.rs.md) (SHA-256 `bf5cb1ad0cfea0b7ef6c9663ca55d2c2cc1ee77a6db5e54710cb1c594a6112b4`).
- [`provider_binding.rs.md`](trade_finance/provider_binding.rs.md) (SHA-256 `62fa00431018670fd32a8aa2f221f3e95a9a972d02d1b0c4310575b4ff0d9a3f`).
- [`terms.rs.md`](trade_finance/terms.rs.md) (SHA-256 `ae3a0f2dee3b7383b19c64a1afa768b23bca92d267b3e2fe51a86edc99e3d94a`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-7085 (NotRun).** Compare the pinned `create_instrument` declaration at source line 93 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_letter_of_credit_is_charged_two_in_a_thousand`, `factoring_is_the_dearest_and_an_advance_payment_the_cheapest`, `the_risk_band_follows_the_face_amount`, `an_instrument_type_the_service_does_not_know_is_refused`, `the_listing_reads_oldest_first_and_narrows_by_status`, `an_instrument_the_company_does_not_hold_is_a_miss`, `settling_moves_the_status_and_answers_with_the_face_amount` No source migration, build, or runtime acceptance was performed.

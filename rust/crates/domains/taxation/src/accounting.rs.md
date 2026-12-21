# accounting.rs design contract

**Contract:** TRUST8-116 · **Owner lane:** Taxation · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/accounting.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Produce authorized versioned assessment facts with exact Money, tax class, rule and period; Accounting owns posting classification.

## Boundary and compatibility

Taxation owns scoped evidence and configured assessment profile. Calculations supply qualified math and Accounting interprets results. No filing occurs in this design package. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TaxAccountingEvidenceMissing for mismatched source period. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-116-A1

Assessment valid for period A cannot act as evidence for B without qualified mapping. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Independent tax settlement application

### Ownership

This file owns qualified return balance and application evidence.

### Does not own

This file does not own moving funds, authority acceptance, assessment recognition or posting.

### Invariants

Preserve legacy file_return/pay_return labels as local statuses. Qualified balance changes only for independently observed payment applied by the owning authority to this exact obligation edition. An applied receipt cannot be used again under a different return or payment retry. Track confirmed payments not yet applied separately; a filed or accepted return need not be paid.

### Integration

~~~text
Tax obligation edition and qualified application receipt
   ↓
Independent tax settlement application
   ↓
Tax balance views and Accounting handoff
~~~

### Scalability

Group applied amounts at an explicit obligation revision with bounded streamed replay.

### Determinism

Bind original payment, application ID, jurisdiction, taxpayer, period and currency.

### Resource safety

Use exact Money and conditional claims on evidence; keep legacy and qualified balances distinguishable.

### Errors

ApplicationReceiptMissing, ScopeMismatch, ReceiptAlreadyApplied.

### Serialization

Exact assessed/observed/applied/outstanding values, currency, distinct receipt references and cutoff.

### Testing

**Proposed; NotRun.** For USD 10 due, USD 6 confirmed but unapplied leaves USD 10; after accepted application USD 4 remains; same receipt elsewhere changes nothing.


## Reconciled future split — documentation only (NotRun)

The pinned active flat source `rust/crates/domains/taxation/src/accounting.rs` remains the sole current module. A nested `mod.rs` is a future plan only; no parallel module or source relocation is authorized. Preserve existing exports and all predecessor bytes.

Exact owning plan: [rust/crates/domains/taxation/TAXATION-DESIGN.md:1713](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L1713).

Inert owner-local facade preserves tax-related current, deferred, recognition, posting and disclosure evidence descriptors kept distinct from statutory filing or ledger effect. Import changes no financial or authority state. Exact direct Rust planned child contracts: tax_accounting_context.rs, tax_accounting_requirements.rs, current/mod.rs, recognition/mod.rs, posting/mod.rs, disclosures/mod.rs.

Exact direct child contracts: `rust/crates/domains/taxation/src/accounting/current/mod.rs.md`, `rust/crates/domains/taxation/src/accounting/disclosures/mod.rs.md`, `rust/crates/domains/taxation/src/accounting/posting/mod.rs.md`, `rust/crates/domains/taxation/src/accounting/recognition/mod.rs.md`, `rust/crates/domains/taxation/src/accounting/tax_accounting_context.rs.md`, `rust/crates/domains/taxation/src/accounting/tax_accounting_requirements.rs.md`.

Original acceptance reference: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#g`. Proposed isolated fixture (NotRun): Two mock tax result records share amount but different approved-source basis and one missing independent receipt. Reader preserves both no filing/posting.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the accounting module surface contract for Taxation `accounting`. The planned target `src/accounting/mod.rs` appears in the [pinned master](../TAXATION-DESIGN.md) at source line 1713.

### Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

### Invariants

Taxation determines qualified tax candidates; Accounting owns treatment and Ledger Services owns durable posting receipt. Deferred projection/timing and current liability are distinct. A report or filing acceptance never proves ledger movement. Expose mapped local interfaces: `current/`, `disclosures/`, `posting/`, `recognition/`, `tax_accounting_context.rs`, `tax_accounting_requirements.rs`. Importing them does not activate policy or perform an external action. Keep the [existing flat module](accounting.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved Taxation inputs and independently owned accounting evidence
   ↓
accounting module surface
   ↓
qualified financial review and reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

### Scalability

No semantic limit is imposed on eligible accounting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `RecognitionUnverified`, `PostingUnknown`, `TemporalBasisMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `TaxFactRef`, `RecognitionPolicy`, `JournalIntent`, `LedgerReceipt`, `Scope`, `ExactAmount`, `Currency`, `TemporalBasis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [G](../TAXATION-ACCEPTANCE-162.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

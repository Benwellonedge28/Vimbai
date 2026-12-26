# accounting.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Tax entries, returns and what is outstanding.

| Rule | Where it is tested |
| --- | --- |
| A tax amount that cannot be read is an error that names the entry; the return was too low before | `a_tax_amount_that_cannot_be_read_is_an_error_and_not_zero` |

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/taxation/src/accounting.rs` to the master-planned future façade `rust/crates/domains/taxation/src/accounting/mod.rs` (master `rust/crates/domains/taxation/TAXATION-DESIGN.md:1713`). The current flat module remains the single active implementation. Current source SHA-256: `ec6a4dbcbac362f0013f354cc1770e41a19f09dc25b56436a4b14f3806054f0c`, predecessor design SHA-256: `61cde9ed2f66d0fea4b7e4daf1b0a8754f194ddc9e20ee2754697eb050748f07`. The current owner contract describes: Produce authorized versioned assessment facts with exact Money, tax class, rule and period; Accounting owns posting classification.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 2 of 2 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `accounting.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_rate` (L62), `list_rates` (L90), `get_rate` (L116), `update_rate` (L124), `create_registration` (L140), `list_registrations` (L162), `calculate` (L208), `calculate_batch` (L246), `create_return` (L298), `list_returns` (L337), `file_return` (L361), `pay_return` (L375), `record_withholding` (L391), `list_withholding` (L414), `summary_report` (L440), `vat_by_jurisdiction` (L499), `deferred_tax` (L572), `liability_schedule` (L606).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
accounting flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`tax_accounting_context.rs.md`](accounting/tax_accounting_context.rs.md) (SHA-256 `f466bdaef74c3054a0b46ff5413a4446097a2e476a8ae743212766e518d8c528`).
- [`tax_accounting_requirements.rs.md`](accounting/tax_accounting_requirements.rs.md) (SHA-256 `3f646ced8d304895b2bbd65b3a1970e9f7585ad64c74c3249104fd737442c6f3`).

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

**Proposed EXT142-FACADE-9412 (NotRun).** Compare the pinned `create_rate` declaration at source line 62 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_sale_with_no_registered_rate_is_taxed_at_the_default`, `a_registered_rate_is_used_instead_of_the_default`, `a_net_amount_is_taxed_on_top`, `a_return_is_measured_from_its_transactions`, `an_adjustment_is_added_to_what_is_due`, `a_withheld_amount_is_worked_out_when_it_is_not_stated`, `a_stated_withheld_amount_is_kept_as_sent`, `the_vat_breakdown_puts_everything_that_is_not_a_sale_on_the_paid_side`, `deferred_tax_splits_assets_from_liabilities`, `only_a_filed_return_is_outstanding`, `a_batch_answers_once_per_transaction` No source migration, build, or runtime acceptance was performed.

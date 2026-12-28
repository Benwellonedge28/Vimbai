# purchases_ledger.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Transactions of suppliers, and the balances worked out from them. Every transaction of the Book is read, however many there are.

| Rule | Where it is tested |
| --- | --- |
| A balance and the payment plan are added up to the last transaction, also when the request follows a page cursor | `a_long_ledger_is_added_up_to_the_last_transaction` |
| Transactions of one day stay in the order they were written, and a supplier has the name last used | `a_long_ledger_is_added_up_to_the_last_transaction` |
| The control account has the refunds in it and agrees with the balances | `the_control_account_knows_of_refunds` |
| A refund undoes a payment: it raises what is owed, and a bill it had settled is open again in the payment plan | `a_refund_undoes_a_payment_on_the_account_and_in_the_payment_plan` |
| An amount that cannot be read gives an error that names the transaction. Other suppliers can still be opened | `an_unreadable_amount_gives_an_error_that_names_the_transaction` |
| A new transaction that moves what is owed has to say by how much. One that moves nothing, such as a memo, leaves the balance it is stamped with alone. Until 2026-12-27 a missing amount was zero, and a memo was stamped as if it had been added | `a_transaction_that_moves_money_says_how_much_and_one_that_does_not_changes_nothing` |

The owner decided on 2026-12-26 that a refund raises what is owed to the supplier. Before that it lowered it.

**Contract:** TRUST6-046 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/src/purchases_ledger.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Project exact purchase obligation and separate observed settlement evidence; retain links to original owner receipts.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PayablesMatchAmbiguous remains unsettled. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-046-A1

Equal values against two vendor IDs cannot match by amount alone. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Keep observed discount separate from payable movement

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `09370238ad9837788e6b59136d6009787599f39f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Payables and ledger effect owner

**Typed input and preconditions:** Book, Supplier, Bill, classified MovementKind, rate basis and exact owner receipt; pinned legacy invoice adds and debit note/payment reduce, some labels do not move balance..

**Required result:** Qualified application consumes remaining native bill and durable proof once; retain legacy arithmetic and shown tolerance separately.

**Failure/no-effect boundary:** Raw label, amount, or overage cannot authorize settlement.

**Acceptance cases (NotRun):**

- B114-09-A: Invoice USD100 and qualified applied USD30 leaves USD70.
- B114-09-B: Legacy discount USD10 with no movement cannot masquerade as posted debit note.


## Consumption of partial acceptance evidence

### Ownership

Payables owns eligible purchase-match proposals, stable supplier obligations and the balance disposition.

### Does not own

It does not own Inventory acceptance, unit conversion, Accounting recognition, posting or money transfer.

### Invariants

Link each bill-line proposal to the precise purchase line and unconsumed qualified [Inventory acceptance deltas](../../inventory/docs/PAYABLES_INTEGRATION.md#receipt-line-eligibility-and-held-quantities). Validate same Book, supplier and terms edition plus exact unit/currency. Use only independently approved qualified match consumption to reduce available evidence. Two competing bill lines cannot consume the same receipt quantity. Held/disputed quantities remain visible but not match-qualified. Neither partial admission nor recorded payment observation reduces outstanding balance without the applicable owner decision.

### Integration

~~~text
Bill lines and exact still-available receipt evidence
   ↓
Payables scoped match proposal and consumption
   ↓
Accounting recognition and verified downstream result
~~~

### Scalability

Reconcile per-line quantities using fixed cutoff and bounded ordered pages, not bill-total-only arithmetic.

### Determinism

Use original supplier/bill/line/receipt identities, terms edition and frozen acceptance cutoff. Require a stable original operation ID across retry.

### Resource safety

Use safe Rust, exact Money and quantity arithmetic, and an authority-owned conditional consume. Unknown replies resolve original operation before a competing match.

### Errors

ReceiptAlreadyConsumed, UnitOrCurrencyMismatch and MatchAmbiguous leave unsupported portions open.

### Serialization

Carry exact accepted/matched/disputed quantities, currency-tagged amounts, receipt and bill-line IDs, evidence revision, original operation and disposition.

### Testing

**Proposed; NotRun.** At USD2 per unit, seven accepted support USD14 of a ten-unit USD20 bill, leaving USD6 disputed. Two competing proposed consumptions of the same seven units cannot both qualify. No proposed match asserts payment.


## Candidate 120: future owner-local module boundary (design-only; NotRun)

The live flat source `src/purchases_ledger.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/payables/PAYABLES-DESIGN.md` line 560; direct owner-local child documentation verified: purchases_context.rs, creditor_transaction_reference.rs, movement_classification.rs, transaction_history.rs, accounts/mod.rs, movements/mod.rs, control/mod.rs, projections/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

The purchase-obligation reader exposes source bill identity, recorded balance status and independently linked settlement evidence as distinct metadata. A matching display amount alone is not evidence of obligation discharge.

Proposed acceptance (NotRun): Two synthetic bills B1 and B2 with equal amounts but distinct bill IDs; a receipt links only to B2. Reading B1 preserves unresolved settlement status and neither view writes any ledger state.

Named existing case: `rust/crates/domains/payables/PAYABLES-ACCEPTANCE-159.md#a` (NotRun).

### Ownership

This file owns the purchases ledger module surface contract for Payables `purchases_ledger`. The planned target `src/purchases_ledger/mod.rs` appears in the [pinned master](../PAYABLES-DESIGN.md) at source line 560.

### Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

### Invariants

Keep creditor and obligation identity separate from names, payee instructions and source documents. Preserve original signed movement history; use qualified source evidence for open amounts and never infer a payable from dispatch or a purchase order alone. Expose declared child interfaces: `accounts/`, `control/`, `creditor_transaction_reference.rs`, `movement_classification.rs`, `movements/`, `projections/`, `purchases_context.rs`, `transaction_history.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](purchases_ledger.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified supplier, obligation and original document evidence
   ↓
purchases ledger module surface
   ↓
scoped open payables and controls
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

### Scalability

No semantic limit is imposed on eligible purchases ledger module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `SourceUnqualified`, `ObligationDuplicate`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `CreditorId`, `ObligationId`, `SourceDocumentRef`, `BookScope`, `SourceRevision`, `Currency`, `Amount`, `DueBasis`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [A](../PAYABLES-ACCEPTANCE-159.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/payables/src/purchases_ledger.rs` to the master-planned future façade `rust/crates/domains/payables/src/purchases_ledger/mod.rs` (master `rust/crates/domains/payables/PAYABLES-DESIGN.md:560`). The current flat module remains the single active implementation. Current source SHA-256: `8a2044fd884c20a1167d3fa3bde73cda336ac1ac73a7dcb58641ca67d5f93637`, predecessor design SHA-256: `dda6a5df625851f38114c789715e98c7779bd4ac1eb2f99abe58e73811d23d2a`. The current owner contract describes: Project exact purchase obligation and separate observed settlement evidence; retain links to original owner receipts.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 4 of 4 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `purchases_ledger.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `record_transaction` (L67), `purchases_control_summary` (L107), `list_creditors` (L164), `creditor_account` (L217), `purchases_reconcile` (L305), `due_plan` (L754), `due_plan_of_book` (L852).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
purchases_ledger flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`purchases_context.rs.md`](purchases_ledger/purchases_context.rs.md) (SHA-256 `b26a8d6701275c19f530dd6e2019d636751bca351f6742115692fb02ff6697dc`).
- [`creditor_transaction_reference.rs.md`](purchases_ledger/creditor_transaction_reference.rs.md) (SHA-256 `747c1f4719c64beeaaffdf4c61a5caa68b8400f049374ae09028c2cba199334c`).
- [`movement_classification.rs.md`](purchases_ledger/movement_classification.rs.md) (SHA-256 `fdd308a2af5ecd6227a58b88938df221ecea0f33881bec563dbc8349be8e573a`).
- [`transaction_history.rs.md`](purchases_ledger/transaction_history.rs.md) (SHA-256 `ff4bc636eb9c3e02b2e3e58f94125e66ae8a33eac59162b4cab0d468377944ff`).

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

**Proposed EXT142-FACADE-8836 (NotRun).** Compare the pinned `record_transaction` declaration at source line 67 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_suppliers_account_lists_what_was_billed_and_paid_with_the_balance_each_left`, `an_account_closes_at_the_balance_the_creditors_list_reports`, `an_account_is_ordered_by_day_even_when_it_was_recorded_out_of_order`, `a_transaction_without_a_date_is_kept_and_sorts_first`, `a_discount_on_the_account_is_shown_as_moving_nothing`, `a_supplier_is_named_from_their_own_entries_and_falls_back_to_the_identifier`, `a_supplier_with_nothing_on_the_books_answers_an_empty_account_rather_than_failing`, `an_account_without_a_supplier_is_refused`, `a_creditors_balance_is_the_replay_of_its_own_transactions`, `the_control_account_is_the_movements_and_its_closing_figure_agrees_with_the_replay`, `an_as_at_date_keeps_only_the_transactions_up_to_that_day`, `reconciling_compares_the_two_and_counts_a_cent_as_agreed`, `a_discount_is_recorded_but_moves_nothing`, `a_transaction_is_stamped_with_the_balance_it_leaves_behind`, `a_purchase_invoice_adds_to_what_is_owed`, `a_transaction_without_a_creditor_is_refused`, `a_payment_clears_the_oldest_bill_first_so_the_open_bill_is_the_newest`, `a_part_paid_oldest_bill_is_late_by_what_is_left_of_it`, `a_bill_falling_due_this_week_is_due_soon_and_a_later_one_can_wait`, `a_bill_with_no_due_date_is_reported_apart_and_never_as_due_today`, `a_supplier_owed_nothing_is_not_in_the_plan`, `a_discount_does_not_clear_a_bill_because_it_moves_nothing`, `the_most_urgent_supplier_is_listed_first`, `a_due_date_that_is_not_a_date_is_refused_rather_than_stored`, `a_bill_recorded_with_its_terms_is_read_back_by_the_plan` No source migration, build, or runtime acceptance was performed.

# expenses.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What was spent, and on what.

| Rule | Where it is tested |
| --- | --- |
| A period holds its whole first and last day, however the caller writes them. Until 2026-12-27 dates were compared as text, and an entry of the first or last day could be left out | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |
| An expense paid in another currency is rounded to the places of the Book's currency | `document_currency.rs`: `a_book_in_yen_gets_no_cents_and_a_book_in_dinars_keeps_the_third_place` |
| The list is in the money the Book keeps now | No test of its own yet; the reading is tested through `stock_adjustments.rs` |

**Contract:** TRUST7-044 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/expenses.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Interpret scoped exact expense and approved allocation, not source ownership or posting.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ExpenseAllocationUnreviewed blocks full amount proposal. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-044-A1

Mixed personal/business receipt cannot be fully posted if allocation missing. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Distinguish paid expense and vendor obligation

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d46245b83ebf2a4e02fbe2fba8c5577abea58852`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting expense journal and ledger commit owner

**Typed input and preconditions:** ExpenseRef, paid/unpaid state, exact gross, explicit tax evidence, scoped accounts and original money movement reference; pinned follows paid cash or owed liability path..

**Required result:** Admit paid branch only with qualified observation and coupled owner effects, unpaid branch creates independent liability effect and no cash credit.

**Failure/no-effect boundary:** Supplier bill or staff approval alone cannot infer a separate expense payment; no money movement.

**Acceptance cases (NotRun):**

- B114-07-A: Unpaid qualified USD15 expense creates liability only.
- B114-07-B: Paid USD15 plus accepted owner cash leg links same observed event once and no new external payment.


## Batch 115 readiness rider: Conserve Book-paid versus employee-funded expenses

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d46245b83ebf2a4e02fbe2fba8c5577abea58852`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting interpretation and Ledger Services

**Typed input and preconditions:** ExpenseId, exact gross/net/tax labels, funding evidence, BookScope and qualified posting receipt; pinned chooses paid cash or owed liability and carries source money..

**Required result:** Independently observe who funded it; employee-funded recognized claim produces reimbursement liability and no Book cash until actual recorded cash legs. Preserve existing paid/unpaid general expense behavior separately.

**Failure/no-effect boundary:** Never apply a staff reimbursement as a duplicate expense. No exact tax claims without current qualified policy supplied by owner.

**Acceptance cases (NotRun):**

- B115-03-A: Recognized employee-funded USD45 creates USD45 liability without Book cash outflow.
- B115-03-B: Later matching USD30 qualified reimbursement reduces liability to 15 without another expense.


## Recover original inclusive expense result

### Ownership

This file owns Scoped expense posting.

### Does not own

This file does not own Provider payment or tax advice.

### Invariants

Preserve tax-inside-gross: identify original components and refuse an invented tax add-on. Separate legal policy from recorded evidence.

### Integration

~~~text
Approved receipt and exact gross/components
   ↓
Recover original inclusive expense result
   ↓
Ledger and expense projection
~~~

### Scalability

Page immutable expense intents.

### Determinism

Pin approved components and exact digest.

### Resource safety

Read owner before retry.

### Errors

OutcomeUnknown, ComponentMismatch.

### Serialization

Gross and parts plus journal receipt.

### Testing

**Proposed; NotRun.** Lose original reply; one verified USD30 expense only.


---

## Candidate 112: planned canonical flat-root migration design

# Ownership

This file owns the proposed Accounting contract for `src/expenses/mod.rs`, listed in the [pinned design](../ACCOUNTING-DESIGN.md). Coordinate capture, qualification and linked posting; separate independently observed payment, tax, reimbursement and accounting.

No implementation file exists at the verified revision. [expenses.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/expenses.rs): The expense creator builds a receipt and its journal lines, using atomic posting with receipt on capable stores; the compatibility path writes journal first and links the expense record afterwards.

Future planned module rust/crates/domains/accounting/src/expenses/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../ACCOUNTING-DESIGN.md) line 1149.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ExpenseId, ExpenseRevision, ServiceDate, Money, AllocationRevision`. Coordinate capture, qualification and linked posting; separate independently observed payment, tax, reimbursement and accounting. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: The expense composition facade separates recorded cost observation, classification and independently confirmed accounting effect. Exact direct child designs: `adjustments.rs.md`, `allocation.rs.md`, `capital_or_revenue.rs.md`, `classification.rs.md`, `recognition.rs.md`, `reimbursement.rs.md`.

# Integration

```text
Approved expense or reimbursement facts
   ↓
Accounting expenses/mod
   ↓
Accounting expense intent or exception review
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `expenses/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Missing allocation inputs; obsolete chart mapping; unverified settlement. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ExpenseId, ExpenseRevision, ServiceDate, Money, AllocationRevision`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): Synthetic draft expense E1 with classification C1 and no journal receipt remains draft, preserve exact revision and no financial effect.

Use the [ACC104-03 acceptance case](../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-03) for the end-to-end boundary. Add module-level checks for this specific rule: Coordinate capture, qualification and linked posting; separate independently observed payment, tax, reimbursement and accounting. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/accounting/src/expenses.rs` to the master-planned future façade `rust/crates/domains/accounting/src/expenses/mod.rs` (master `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:1149`). The current flat module remains the single active implementation. Current source SHA-256: `47f4662415d836440f12956136ec0733c7814c288fc87f82ab9cd4f2aff55596`, predecessor design SHA-256: `1950565024bc67456d7c88a2c42e9c52b5ed03c75d9e432353fc2a0da442a589`. The current owner contract describes: Interpret scoped exact expense and approved allocation, not source ownership or posting.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 6 of 6 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `expenses.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `committed_expense` (L109), `create_expense` (L128), `list_expenses` (L346).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
expenses flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`recognition.rs.md`](expenses/recognition.rs.md) (SHA-256 `5da51d3ed0cabea4a3ce8f570539410c078908fe90c288e3fe8ae8eacbb2955d`).
- [`classification.rs.md`](expenses/classification.rs.md) (SHA-256 `76b2061e5630df5af3b68a8d00c76362a96ec34f7ed212e870acc2dd4f3ffb6d`).
- [`allocation.rs.md`](expenses/allocation.rs.md) (SHA-256 `206d4eb2e9886bdaf61b51384e597bfca1a95fd17e80482d26a6a8499a6ae2de`).
- [`reimbursement.rs.md`](expenses/reimbursement.rs.md) (SHA-256 `ff23974e46ff273be6f358ef240cbb49d85a54287526505a3de80e65b1febce4`).
- [`capital_or_revenue.rs.md`](expenses/capital_or_revenue.rs.md) (SHA-256 `83fd942b72d5954dd51d0e46ea2d1f8047c23e41520c04da7566db4ff0a0f635`).
- [`adjustments.rs.md`](expenses/adjustments.rs.md) (SHA-256 `6fb71e98356d1880d4cb66d0ba21d7e4999b31e1691da22cd8e07500adb87c54`).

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

**Proposed EXT142-FACADE-4288 (NotRun).** Compare the pinned `committed_expense` declaration at source line 109 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `an_expense_still_owed_credits_payables_and_touches_no_cash`, `an_expense_already_paid_moves_the_cash_book_and_the_ledger_together`, `tax_inside_the_expense_is_reclaimed_on_its_own_account`, `a_cost_in_another_money_is_carried_into_the_books_money`, `an_expense_of_nothing_a_missing_reference_and_a_missing_account_are_all_refused`, `a_payment_without_the_chart_account_it_sits_in_is_refused`, `tax_bigger_than_the_expense_is_refused`, `the_same_reference_cannot_be_recorded_twice`, `recorded_expenses_are_listed_newest_first_and_can_be_narrowed` No source migration, build, or runtime acceptance was performed.

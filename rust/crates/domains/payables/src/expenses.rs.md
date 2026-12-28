# expenses.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Expense claims of staff, their approval, and the summary.

| Rule | Where it is tested |
| --- | --- |
| The summary counts every claim. With a `limit` it counts that page only; before 2026-12-26 it always counted a page, 100 claims unless told otherwise | `the_summary_counts_every_claim_unless_a_page_of_them_is_asked_for` |
| An expense that names no currency is in the Book's own; until 2026-12-27 in dollars | `an_expense_that_names_no_currency_is_in_the_books_own` |

**Batch 062 implementation handoff reconciliation.** Preserve legacy pending claim behavior; reviewed OCR draft does not admit a pending claim or skip approval. See [operation contracts](../../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST6-044 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/src/expenses.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Stage approved exact expense facts and original receipt provenance; owner retains posting authority.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ExpenseEvidenceMismatch blocks proposal. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-044-A1

Duplicate scan with same origin does not create new bill under fresh ID. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Do not infer supplier debt from staff approval

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0792c246e4880d53dc71fb41a33260b7adc6e6a2`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Payables staff-claim register, supplier bill owner separate

**Typed input and preconditions:** BookScope, ClaimRevision, review state, separate supplier/counterparty and effect reference. Pinned new claim is pending and narrow approval response exists..

**Required result:** Keep ClaimApproval, SupplierBill and PostedPayable distinct. Report coverage by selected page rather than assume full register.

**Failure/no-effect boundary:** No cross-entity amount-only dedup or implied debt from pending/approved claim.

**Acceptance cases (NotRun):**

- B114-10-A: Pending staff claim USD15 never enters qualified supplier aging.
- B114-10-B: Approved expense15 and bill15 must be independently resolved by original identity.


## Batch 115 readiness rider: Treat expense claim approval separately from liability creation

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0792c246e4880d53dc71fb41a33260b7adc6e6a2`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Payables claim owner; Accounting recognizes approved obligations

**Typed input and preconditions:** ClaimId, ClaimRevision, employee actor, scoped approved amount, original spend evidence and DecisionId; pinned new claims pending and compatibility summaries limited to listing scope..

**Required result:** Preserve claim and approval readback, support independently qualified partial approval on an explicitly new profile, and distinguish recognized reimbursement payable.

**Failure/no-effect boundary:** Approval alone never starts payment, creates vendor AP or qualifies a Book-cash effect; restricted evidence stays scoped.

**Acceptance cases (NotRun):**

- B115-02-A: Claim USD60 with USD45 authorized leaves only USD45 eligible for subsequent liability review.
- B115-02-B: Rejected balance USD15 stays historical and is never included in qualified liability or external payment.


## Advance application and reimbursement outcome are separate

### Ownership

This file owns approved expense obligation view and qualified applied advance tracking.

### Does not own

This file does not own executing money transfers, settling via approval alone, or posting.

### Invariants

Legacy approval state does not prove reimbursement. Qualified expense view records claim revision, independently verified advance receipt, its scoped application and remaining reimbursement separately. A USD 20 advance not applied to this claim cannot reduce its obligation; one approved advance cannot be consumed across two claims.

### Integration

~~~text
Approved expense and verified advance/application evidence
   ↓
Advance application and reimbursement outcome are separate
   ↓
Payables balance and Accounting recognition readers
~~~

### Scalability

Read a bounded exact claim/application ledger at a frozen cutoff.

### Determinism

Freeze claim revision, original advance and operation, employee and Book IDs.

### Resource safety

Check scope and remaining eligible advance at its approving owner. Do not infer payment from approved balance.

### Errors

AdvanceUnapplied, ApplicationConflict, ReimbursementUnverified.

### Serialization

Claim, approved amount, applied advance, residual and independent reimbursement evidence states.

### Testing

**Proposed; NotRun.** USD 50 claim with USD 20 verified but unapplied advance remains USD 50; qualified application yields USD 30 due, not already paid.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/expenses.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/payables/PAYABLES-DESIGN.md` line 819; direct owner-local child documentation verified: expense_registry.rs, expense_reference.rs, expense_context.rs, expense_status.rs, expense_classification.rs, claims/mod.rs, categories/mod.rs, evidence/mod.rs, validation/mod.rs, approvals/mod.rs, reimbursements/mod.rs, summaries/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Expense root exposes expense descriptors, category registry and owner evidence metadata separately; no recorded claim or display status authorizes reimbursement.

Proposed acceptance (NotRun): Two claims share category name and amount but different original IDs and only one supplied review reference; reader preserves both and does not reimburse.

Named existing case: `rust/crates/domains/payables/PAYABLES-ACCEPTANCE-159.md#f` (NotRun).

### Ownership

This file owns the expenses module surface contract for Payables `expenses`. The planned target `src/expenses/mod.rs` appears in the [pinned master](../PAYABLES-DESIGN.md) at source line 819.

### Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

### Invariants

Claim, travel authorization, budget availability, approved reimbursement, recognized expense and verified settlement are separate. Protect employee and receipt data, and prohibit live payments or advances. Expose declared child interfaces: `approvals/`, `categories/`, `claims/`, `evidence/`, `expense_classification.rs`, `expense_context.rs`, `expense_reference.rs`, `expense_registry.rs`, `expense_status.rs`, `reimbursements/`, `summaries/`, `validation/`. Import is inert and cannot approve or move money. Keep the [existing flat module](expenses.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
reviewed claims, reservations and authorized operational evidence
   ↓
expenses module surface
   ↓
expense and reimbursement review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

### Scalability

No semantic limit is imposed on eligible expenses module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ClaimUnapproved`, `AdvanceUnapplied`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ClaimId`, `EmployeeRef`, `BookScope`, `ApprovalRef`, `AdvanceRef`, `Currency`, `Amount`, `ExpenseOwnerStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [F](../PAYABLES-ACCEPTANCE-159.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/payables/src/expenses.rs` to the master-planned future façade `rust/crates/domains/payables/src/expenses/mod.rs` (master `rust/crates/domains/payables/PAYABLES-DESIGN.md:819`). The current flat module remains the single active implementation. Current source SHA-256: `092eb2b91a56424a59bb2a0ac0676ebf9c29c621c80bd47f39a38ddc1fe75910`, predecessor design SHA-256: `e3576db37d35739a8181d4bfbb2b60fcc9fb37e20452486bebfd53ab1de1b54d`. The current owner contract describes: Stage approved exact expense facts and original receipt provenance; owner retains posting authority.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 5 of 5 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `expenses.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `claim_expense` (L62), `list_expense_claims` (L124), `approve_expense` (L155), `reject_expense` (L175), `expense_summary` (L195).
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

- [`expense_registry.rs.md`](expenses/expense_registry.rs.md) (SHA-256 `974ecec5b429910f44d641ded15ca77fb5caa73a18425dd5e624ec628fcb93e5`).
- [`expense_reference.rs.md`](expenses/expense_reference.rs.md) (SHA-256 `8c8959d630a60cd011447bd11df222a7b479035178a4bb18416cdc68b0a8718c`).
- [`expense_context.rs.md`](expenses/expense_context.rs.md) (SHA-256 `bb92c0034efab09971ea26bac3244ad349fe16e3b414ccf14829cc0a42d8dbab`).
- [`expense_status.rs.md`](expenses/expense_status.rs.md) (SHA-256 `8e9136ca2eb8b555e8c704e6c18b411fcc3c1683dda8c4c660a76c5c3e4a41ba`).
- [`expense_classification.rs.md`](expenses/expense_classification.rs.md) (SHA-256 `3e59148201400bc24eaf8f10ad2696043ad129222a6600cfae416df02b781e0f`).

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

**Proposed EXT142-FACADE-8835 (NotRun).** Compare the pinned `claim_expense` declaration at source line 62 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `an_expense_arrives_pending_whatever_the_caller_said`, `an_expense_of_nothing_is_refused`, `a_category_outside_the_accepted_kinds_is_refused`, `the_listing_is_narrowed_by_category_and_state`, `a_page_larger_than_the_largest_is_refused`, `approving_records_who_and_answers_three_fields`, `rejecting_records_why`, `a_claim_that_is_not_the_callers_answers_as_a_missing_one`, `the_summary_adds_by_category_and_counts_by_state`, `the_summary_counts_the_listings_own_page_rather_than_everything` No source migration, build, or runtime acceptance was performed.

# expenses.rs design contract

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

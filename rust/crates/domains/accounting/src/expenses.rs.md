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

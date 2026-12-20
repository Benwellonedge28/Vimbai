# expenses.rs design contract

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

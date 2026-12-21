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

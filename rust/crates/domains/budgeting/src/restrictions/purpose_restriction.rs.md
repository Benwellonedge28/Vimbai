# Ownership

This file owns purpose restriction for Budgeting.

Exact planned placement: [pinned master](../../BUDGETING-DESIGN.md) at source line 1439; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own statutory authority, security permission, cash, accounting recognition or ledger posting.

# Invariants

Planned module; absent at the pin. BUDGETING-DESIGN.md line 1439 specifies src/restrictions/purpose_restriction.rs.

Required behavior: Version donor/fund purpose and allowed uses separately from plan allocation label.

Reconciliation rule: The purpose requirement descriptor stores supplied purpose-reference identity and edition independently of reported usage or approval.

# Integration

```text
authorised budget requester and externally qualified owner evidence
   ↓
purpose restriction for Budgeting
   ↓
authorised budget-control or reporting consumer
```

# Scalability

No semantic limit is imposed on qualified fiscal periods, budget lines or commitments. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, fiscal cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, currency, fiscal period, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical case `PF70-05` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1536; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A mock stationery request references purpose S2 and no approval/usage evidence; display S2, both statuses absent.

PF70-05 (NotRun): A capital-restricted receipt arrives while unrelated operating expenditure has capacity but no eligible funds. Expected: Do not authorise prohibited use or assume unrestricted cash; expose restricted source and reason.


---



### Revision 70: Purpose Restriction For Budgeting

**Planned; NotRun.** `src/restrictions/purpose_restriction.rs` is absent from `2187ba166dcc`; see [BUDGETING-DESIGN.md](../../BUDGETING-DESIGN.md), pinned blob `22ee64f2ec6dda5d2d27c3ce2f20ac00dae50c5b`, line 1439.

Version donor/fund purpose and allowed uses separately from plan allocation label.

Acceptance: PF70-05 (NotRun): A capital-restricted receipt arrives while unrelated operating expenditure has capacity but no eligible funds. Expected: Do not authorise prohibited use or assume unrestricted cash; expose restricted source and reason.


## Reconciled misplaced design requirements (NotRun)

<!-- Budgeting purpose restriction contract; planned design only, no implementation claimed. -->

## Ownership

This file owns the purpose restriction contract for Budgeting `restrictions`. The planned target `src/restrictions/purpose_restriction.rs` appears in the pinned master at source line 1439.

## Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

## Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Keep purpose restriction attached to the named funding record and its scoped validity; distinguish missing, requested, accepted and independently verified.

## Integration

~~~text
approved plan or qualified authority and original operation
   ↓
Budgeting purpose restriction contract
   ↓
Budgeting durable quantitative controls
~~~

## Scalability

No semantic limit is imposed on eligible purpose restriction work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

## Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

## Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

## Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

## Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

## Testing

**Proposed; NotRun.** Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped purpose restriction evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

# Ownership

This file owns period restriction for Budgeting.

Exact planned placement: [pinned master](../../BUDGETING-DESIGN.md) at source line 1440; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own statutory authority, security permission, cash, accounting recognition or ledger posting.

# Invariants

Planned module; absent at the pin. BUDGETING-DESIGN.md line 1440 specifies src/restrictions/period_restriction.rs.

Required behavior: Bind eligible date interval and fiscal cut; do not carry unspent funds into new authorised use by default.

Reconciliation rule: Preserve supplied period-reference and version distinctly from any observed eligibility result; do not compute legal or financial cutoffs.

# Integration

```text
authorised budget requester and externally qualified owner evidence
   ↓
period restriction for Budgeting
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

Historical case `PF70-07` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1538; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy expense proposal references period P2 and policy edition B1, with no review result; display both references and result absent.

PF70-07 (NotRun): End-of-year balances show unused authority without signed carry-forward. Expected: Close against historic period; no automatic next-year allowance. Approved carry-forward links two years without rewriting either.


---



### Revision 70: Period Restriction For Budgeting

**Planned; NotRun.** `src/restrictions/period_restriction.rs` is absent from `2187ba166dcc`; see [BUDGETING-DESIGN.md](../../BUDGETING-DESIGN.md), pinned blob `22ee64f2ec6dda5d2d27c3ce2f20ac00dae50c5b`, line 1440.

Bind eligible date interval and fiscal cut; do not carry unspent funds into new authorised use by default.

Acceptance: PF70-07 (NotRun): End-of-year balances show unused authority without signed carry-forward. Expected: Close against historic period; no automatic next-year allowance. Approved carry-forward links two years without rewriting either.


## Reconciled misplaced design requirements (NotRun)

<!-- Budgeting period restriction contract; planned design only, no implementation claimed. -->

## Ownership

This file owns the period restriction contract for Budgeting `restrictions`. The planned target `src/restrictions/period_restriction.rs` appears in the pinned master at source line 1440.

## Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

## Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Pin period restriction with source edition, authorized scope and explicit time basis. Historical data does not reinterpret itself after an approval or policy change.

## Integration

~~~text
approved plan or qualified authority and original operation
   ↓
Budgeting period restriction contract
   ↓
Budgeting durable quantitative controls
~~~

## Scalability

No semantic limit is imposed on eligible period restriction work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

## Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

## Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

## Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

## Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

## Testing

**Proposed; NotRun.** Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped period restriction evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

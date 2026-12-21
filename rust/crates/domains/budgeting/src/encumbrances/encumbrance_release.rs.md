# Ownership

This file owns encumbrance release for Budgeting.

Exact planned placement: [pinned master](../../BUDGETING-DESIGN.md) at source line 1365; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own statutory authority, security permission, cash, accounting recognition or ledger posting.

# Invariants

Planned module; absent at the pin. BUDGETING-DESIGN.md line 1365 specifies src/encumbrances/encumbrance_release.rs.

Required behavior: Release only remaining encumbrance under current authority, retaining prior expenditure and owner receipts.

Reconciliation rule: An observed release-reference descriptor and original encumbrance record remain independently identifiable in history.

# Integration

```text
authorised budget requester and externally qualified owner evidence
   ↓
encumbrance release for Budgeting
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

Historical case `PF70-03` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1534; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): A toy encumbrance E1 references requested release R2, without observed receipt; read E1 and R2 as request only.

PF70-03 (NotRun): USD30 of a USD70 open commitment becomes verified budget-basis expenditure. Expected: Keep USD40 outstanding commitment plus USD30 actual, with no double deduction; accounting recognition remains qualified separately.


---



### Revision 70: Encumbrance Release For Budgeting

**Planned; NotRun.** `src/encumbrances/encumbrance_release.rs` is absent from `2187ba166dcc`; see [BUDGETING-DESIGN.md](../../BUDGETING-DESIGN.md), pinned blob `22ee64f2ec6dda5d2d27c3ce2f20ac00dae50c5b`, line 1365.

Release only remaining encumbrance under current authority, retaining prior expenditure and owner receipts.

Acceptance: PF70-03 (NotRun): USD30 of a USD70 open commitment becomes verified budget-basis expenditure. Expected: Keep USD40 outstanding commitment plus USD30 actual, with no double deduction; accounting recognition remains qualified separately.


## Preserved relocated planning-design requirements (NotRun)

<!-- Budgeting encumbrance release contract; planned design only, no implementation claimed. -->

## Ownership

This file owns the encumbrance release contract for Budgeting `encumbrances`. The planned target `src/encumbrances/encumbrance_release.rs` appears in the pinned master at source line 1365.

## Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

## Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Bind encumbrance release to qualified status, exact available capacity, period and original scope. No approval or reservation status proves recognition, transfer or posting.

## Integration

~~~text
approved plan or qualified authority and original operation
   ↓
Budgeting encumbrance release contract
   ↓
Budgeting durable quantitative controls
~~~

## Scalability

No semantic limit is imposed on eligible encumbrance release work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

## Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

## Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

## Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

## Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

## Testing

**Proposed; NotRun.** Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice. Separate synthetic fixture: Provide reviewed encumbrance release evidence for fictional revision 1 and substitute revision 2. The earlier review is historical only; issue no operative approval and make no external or financial change.

### Placement boundary clarification (NotRun)

Exact canonical owner: [rust/crates/domains/budgeting/BUDGETING-DESIGN.md:1365](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L1365). An encumbrance release observation names the exact unconsumed reservation and an independent release receipt, not a new source of funding.

Synthetic reservation 70 has 40 remaining; a release note of 40 without a matching receipt remains proposed, not available funds. Proposed synthetic test only; no financial effect.

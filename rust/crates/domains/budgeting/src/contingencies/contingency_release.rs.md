<!-- Budgeting contingency release contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the contingency release contract for Budgeting `contingencies`. The planned target `src/contingencies/contingency_release.rs` appears in the pinned master at source line 1450.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Bind contingency release to qualified status, exact available capacity, period and original scope. No approval or reservation status proves recognition, transfer or posting.

# Integration

~~~text
approved plan or qualified authority and original operation
   ↓
Budgeting contingency release contract
   ↓
Budgeting durable quantitative controls
~~~

# Scalability

No semantic limit is imposed on eligible contingency release work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice. Separate synthetic fixture: Provide reviewed contingency release evidence for fictional revision 1 and substitute revision 2. The earlier review is historical only; issue no operative approval and make no external or financial change.

## Placement boundary clarification (NotRun)

Exact canonical owner: [rust/crates/domains/budgeting/BUDGETING-DESIGN.md:1450](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L1450). A release record identifies a previously allocated contingency and its approved edition; an observation alone cannot reallocate funds.

Synthetic contingency C@1 has a 20 release proposal while C@2 replaces the estimate. Preserve the older proposal, with no effective release. Proposed synthetic test only; no financial effect.

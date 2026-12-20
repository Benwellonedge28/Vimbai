<!-- Budgeting carry forward authority contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the carry forward authority contract for Budgeting `carry_forward`. The planned target `src/carry_forward/carry_forward_authority.rs` appears in the pinned master at source line 1523.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Move only under approved period-to-period authority, and pair the carried amount with the closed source record rather than reactivating it.

# Integration

~~~text
approved plan or qualified authority and original operation
   ↓
Budgeting carry forward authority contract
   ↓
Budgeting durable quantitative controls
~~~

# Scalability

No semantic limit is imposed on eligible carry forward authority work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice. Separate synthetic fixture: Provide reviewed carry forward authority evidence for fictional revision 1 and substitute revision 2. The earlier review is historical only; issue no operative approval and make no external or financial change.

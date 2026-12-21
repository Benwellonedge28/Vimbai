<!-- Authorised Exception evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the authorised exception verification fixture for Budgeting `tests/controls`. The pinned owner design declares `tests/controls/authorised_exception.rs` at line 3426.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Use an isolated scoped fixture for authorised exception. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

# Integration

~~~text
approved plan or qualified authority and original operation
   ↓
Authorised Exception evidence boundary
   ↓
Budgeting durable quantitative controls
~~~

# Scalability

No semantic limit is imposed on eligible authorised exception work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice. At the authorised exception boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Exceptions require independently approved evidence. Compare the independent source result, not an inferred write.

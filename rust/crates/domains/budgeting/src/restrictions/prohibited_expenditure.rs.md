<!-- Budgeting prohibited expenditure contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the prohibited expenditure contract for Budgeting `restrictions`. The planned target `src/restrictions/prohibited_expenditure.rs` appears in the pinned master at source line 1438.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Keep prohibited expenditure attached to the named restrictions record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
approved plan or qualified authority and original operation
   ↓
Budgeting prohibited expenditure contract
   ↓
Budgeting durable quantitative controls
~~~

# Scalability

No semantic limit is imposed on eligible prohibited expenditure work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped prohibited expenditure evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## Placement boundary clarification (NotRun)

Exact canonical owner: [rust/crates/domains/budgeting/BUDGETING-DESIGN.md:1438](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/budgeting/BUDGETING-DESIGN.md#L1438). A prohibited expenditure reference carries the supplied restriction edition and its applicability scope; the descriptor cannot establish wrongdoing or reject a real expenditure.

Two fictional cost proposals reference different restriction editions, one unknown; retain unknown applicability independently of numerical equality, no adverse decision. Proposed synthetic test only; no financial effect.

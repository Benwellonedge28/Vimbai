<!-- Src Appropriation Control Balances module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named balances module interfaces, including `actual_expenditure.rs`, `allocated_appropriation.rs`, `appropriation_balance.rs`, `available_appropriation.rs`, `committed_appropriation.rs`, `original_appropriation.rs`, `reserved_appropriation.rs`, `revised_appropriation.rs`. The pinned owner design declares `src/appropriation_control/balances/mod.rs` at line 1217.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Expose declared child interfaces: `actual_expenditure.rs`, `allocated_appropriation.rs`, `appropriation_balance.rs`, `available_appropriation.rs`, `committed_appropriation.rs`, `original_appropriation.rs`, `reserved_appropriation.rs`, `revised_appropriation.rs`. Importing them does not authorize a mutation. Expose each previously verified child interface only in its declared role: `actual_expenditure.rs`, `allocated_appropriation.rs`, `appropriation_balance.rs`, `available_appropriation.rs`, `committed_appropriation.rs`, `original_appropriation.rs`, `reserved_appropriation.rs`, `revised_appropriation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved plan or qualified authority and original operation
   ↓
Src Appropriation Control Balances module boundary
   ↓
Budgeting durable quantitative controls
~~~

# Scalability

No semantic limit is imposed on eligible appropriation control / balances module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice. In a synthetic composition fixture, import each previously qualified child (`actual_expenditure.rs`, `allocated_appropriation.rs`, `appropriation_balance.rs`, `available_appropriation.rs`, `committed_appropriation.rs`, `original_appropriation.rs`, `reserved_appropriation.rs`, `revised_appropriation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

<!-- Rejected approval not accepted; planned design only, no implementation claimed. -->

# Ownership

This file owns the rejected approval not accepted verification fixture for Procurement `tests/regression`. The pinned owner design declares `tests/regression/rejected_approval_not_accepted.rs` at line 3080.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Use synthetic scoped vendors, inert bids and no real external activity; assert independent owner outcomes and exact accepted quantities rather than absence of an exception. Show Blocked or NotRun for missing capabilities. Use isolated synthetic evidence for rejected approval not accepted; assert exact qualified state, owner receipts and coverage. No live counterparties, vehicle or stock movement.

# Integration

~~~text
inert scoped procurement fixtures
   ↓
Rejected approval not accepted
   ↓
independent acceptance evidence
~~~

# Scalability

No semantic limit is imposed on eligible rejected approval not accepted work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureInvalid`, `CapabilityUnavailable`, `AssertionFailed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FixtureId`, `Scope`, `SourceRevisions`, `ExpectedOutcome`, `ResourceBudget`, `RunStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Power loss after request approval is injected against isolated records. Reconcile original approval and no duplicate effect; remote backend or policy not exercised is explicitly NotRun. For rejected approval not accepted, run the following synthetic assertion without contacting real owners or providers: Compare same-valued records from two source identities. Only the matching owner reference qualifies; replay that accepted reference and observe no additional effect.

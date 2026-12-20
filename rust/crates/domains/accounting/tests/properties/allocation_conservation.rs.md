<!-- Allocation conservation; planned design only, no implementation claimed. -->

# Ownership

This file owns the allocation conservation verification fixture for Accounting `tests/properties`. The pinned owner design declares `tests/properties/allocation_conservation.rs` at line 1721.

# Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment.

# Invariants

Use independent expected results and capability evidence. Skipped tests or missing backend are NotRun, not Pass; assert exact accounting meaning and occurrence alongside totals. Do not qualify PostgreSQL using SQLite. Assert exact source total equals assigned and unassigned values within a single currency across all cases.

# Integration

~~~text
isolated owner-qualified Accounting and receipt fixtures
   ↓
Allocation conservation
   ↓
compatibility and conformance review
~~~

# Scalability

No semantic limit is imposed on eligible allocation conservation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureInvalid`, `BackendUnavailable`, `InvariantFailed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FixtureId`, `SourceSnapshot`, `Engine`, `Scope`, `OperationId`, `ExpectedReceipt`, `ExactOutput`, `OutcomeStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Run a separately configured backend fixture for complete source-to-receipt behavior. A missing database means NotRun; equal totals with mismatched IDs fail. For allocation conservation, run the following synthetic assertion without contacting real owners or providers: Compare same-valued records from two source identities. Only the matching owner reference qualifies; replay that accepted reference and observe no additional effect.

# Ownership

This file owns the sqlite conformance verification fixture for Accounting `tests/integration`. The planned target `tests/integration/sqlite_conformance.rs` appears in the [pinned master](../../ACCOUNTING-DESIGN.md) at pinned source line 1714.

# Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment.

# Invariants

Use independent expected results and capability evidence. Skipped tests or missing backend are NotRun, not Pass; assert exact accounting meaning and occurrence alongside totals. Do not qualify PostgreSQL using SQLite. Use an isolated real SQLite database; evidence from SQLite cannot qualify any differently configured backend.

Verify durable accounting parity from independently read receipt, source references and constituent postings, not numerical totals alone.

# Integration

```text
isolated owner-qualified Accounting and receipt fixtures
   ↓
sqlite conformance
   ↓
compatibility and conformance review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible sqlite conformance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureInvalid`, `BackendUnavailable`, `InvariantFailed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FixtureId`, `SourceSnapshot`, `Engine`, `Scope`, `OperationId`, `ExpectedReceipt`, `ExactOutput`, `OutcomeStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Seed two equal-value source records with different owner IDs, reopen the isolated store and swap source attribution in the comparison manifest. Equal totals must fail parity; unchanged source through reopen ought to pass without another adjustment.

Shared acceptance context: Apply [P](../../ACCOUNTING-ACCEPTANCE-154.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

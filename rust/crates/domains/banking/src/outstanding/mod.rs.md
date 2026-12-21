# Ownership

This file owns the outstanding module surface contract for Banking `outstanding`. The planned target `src/outstanding/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 1614.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Require compatible tenant/account/currency, direction and semantics before scoring. Equal top candidates stay ambiguous. One-to-many or many-to-many groups must reconcile exact signed totals and prevent double allocation. Residuals stay explicit; do not post from a weak match. Expose declared child interfaces: `categories/`, `lifecycle/`, `outstanding_age.rs`, `outstanding_item.rs`, `outstanding_query.rs`, `outstanding_registry.rs`, `outstanding_status.rs`. Import is inert and cannot approve or move money.

Outstanding projection derives from exact unallocated scoped evidence and keeps uncertainty separate from residual amounts.

# Integration

```text
qualified statements, book entries and approved match policy
   ↓
outstanding module surface
   ↓
reconciliation decisions and exceptions
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible outstanding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MatchAmbiguous`, `ResidualUnresolved`, `SourceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CandidateId`, `StatementRowId`, `BookEntryId`, `AccountRef`, `Currency`, `ExactAmount`, `MatchEdition`, `OriginalSource`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A USD30 observation with USD10 accepted match has USD20 residual; an unqualified USD5 candidate does not reduce it.

Apply [D](../../BANKING-ACCEPTANCE-157.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

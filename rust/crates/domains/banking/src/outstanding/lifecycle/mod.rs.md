# Ownership

This file owns the outstanding / lifecycle module surface contract for Banking `outstanding/lifecycle`. The planned target `src/outstanding/lifecycle/mod.rs` appears in the [pinned master](../../../BANKING-DESIGN.md) at source line 1633.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Require compatible tenant/account/currency, direction and semantics before scoring. Equal top candidates stay ambiguous. One-to-many or many-to-many groups must reconcile exact signed totals and prevent double allocation. Residuals stay explicit; do not post from a weak match. Expose declared child interfaces: `outstanding_carry_forward.rs`, `outstanding_creation.rs`, `outstanding_expiry_review.rs`, `outstanding_history.rs`, `outstanding_resolution.rs`. Import is inert and cannot approve or move money.

# Integration

```text
qualified statements, book entries and approved match policy
   ↓
outstanding / lifecycle module surface
   ↓
reconciliation decisions and exceptions
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible outstanding / lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MatchAmbiguous`, `ResidualUnresolved`, `SourceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CandidateId`, `StatementRowId`, `BookEntryId`, `AccountRef`, `Currency`, `ExactAmount`, `MatchEdition`, `OriginalSource`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [D](../../../BANKING-ACCEPTANCE-157.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L1633) declares this planned module, not an active implementation. Extend [D](../../../BANKING-ACCEPTANCE-157.md#d) using isolated synthetic fixtures only.

Only independent exact-revision evidence permits Pending to Resolved. Replay gives one result and preserves historical pending label at its prior cutoff.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.

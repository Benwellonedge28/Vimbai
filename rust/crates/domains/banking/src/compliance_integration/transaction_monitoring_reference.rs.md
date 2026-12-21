# Ownership

This file owns the transaction monitoring reference contract for Banking `compliance_integration`. The planned target `src/compliance_integration/transaction_monitoring_reference.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2343.

Exact owning design pin: [rust/crates/domains/banking/BANKING-DESIGN.md:2343](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L2343).

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Preserve original legacy states and IDs. No fake balances, unconfirmed completion, or inferred fraud may be promoted from a label. A signal remains non-executing; ambiguous migration is stopped. Transaction monitoring reference carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

**File-specific invariant:** Retain a previously issued external administrative compliance-review document reference scoped to an ordinary business statement report, without monitoring transactions, detecting behavior or taking adverse action.

# Integration

```text
verified scoped historical records or derived signals
   ↓
transaction monitoring reference
   ↓
qualification and operator review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible transaction monitoring reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `SignalUnverified`, `MappingAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceId`, `LegacyEdition`, `Scope`, `MappingEdition`, `Snapshot`, `Coverage`, `ObservedStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [J](../../BANKING-ACCEPTANCE-157.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Synthetic statement S@1 has external review pointer M1; S@2 changed and no review. Reader preserves M1 historical metadata, S@2 unresolved, no monitoring or account action.

Original acceptance trace: `rust/crates/domains/banking/BANKING-ACCEPTANCE-157.md#j`. This is design qualification only; execution and owner acceptance remain NotRun.

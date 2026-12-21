# Ownership

This file owns the risk assessment reference contract for Banking `risk_integration`. The planned target `src/risk_integration/risk_assessment_reference.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2336.


Exact planned placement: [pinned master](../../BANKING-DESIGN.md) at source line 2336; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Preserve original legacy states and IDs. No fake balances, unconfirmed completion, or inferred fraud may be promoted from a label. A signal remains non-executing; ambiguous migration is stopped. Risk assessment reference carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

Reconciliation rule: A risk reference preserves assessment issuer, version and observed scope and cannot substitute for a banking relationship record.

# Integration

```text
verified scoped historical records or derived signals
   ↓
risk assessment reference
   ↓
qualification and operator review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible risk assessment reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `SignalUnverified`, `MappingAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceId`, `LegacyEdition`, `Scope`, `MappingEdition`, `Snapshot`, `Coverage`, `ObservedStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Synthetic relationship R references assessment A version 1; version 2 exists but a historical read of R retains version 1 without editing either.

Apply [J](../../BANKING-ACCEPTANCE-157.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

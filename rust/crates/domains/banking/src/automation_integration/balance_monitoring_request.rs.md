<!-- Balance Monitoring Request; planned design only, no implementation claimed. -->

# Ownership

This file owns the balance monitoring request contract for Banking `automation_integration`. The planned target `src/automation_integration/balance_monitoring_request.rs` is declared in its pinned owner design, line 2205.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Preserve original legacy states and IDs. No fake balances, unconfirmed completion, or inferred fraud may be promoted from a label. A signal remains non-executing; ambiguous migration is stopped. Publish balance monitoring request with currency, basis and availability evidence. A plan, limit, internally booked value or placeholder is not spendable funds.

# Integration

~~~text
verified scoped historical records or derived signals
   ↓
Balance Monitoring Request
   ↓
qualification and operator review
~~~

# Scalability

No semantic limit is imposed on eligible balance monitoring request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `SignalUnverified`, `MappingAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceId`, `LegacyEdition`, `Scope`, `MappingEdition`, `Snapshot`, `Coverage`, `ObservedStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two historical feeds total the same amount but map to different accounts. Cutover blocks on original identity mismatch, while legacy reads stay unchanged. In the balance monitoring request projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.

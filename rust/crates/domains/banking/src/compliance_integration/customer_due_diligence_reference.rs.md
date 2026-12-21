# Ownership

This file owns the customer due diligence reference contract for Banking `compliance_integration`. The planned target `src/compliance_integration/customer_due_diligence_reference.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2342.

Exact owning design pin: [rust/crates/domains/banking/BANKING-DESIGN.md:2342](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L2342).

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Preserve original legacy states and IDs. No fake balances, unconfirmed completion, or inferred fraud may be promoted from a label. A signal remains non-executing; ambiguous migration is stopped. Customer due diligence reference carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

**File-specific invariant:** An opaque external administrative review-document pointer binds exact original customer record edition and reviewer label, not personal screening, identity decision or account eligibility.

# Integration

```text
verified scoped historical records or derived signals
   ↓
customer due diligence reference
   ↓
qualification and operator review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible customer due diligence reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fixture synthetic statement-account record A@1 has review D1 and amendment A@2 lacks matching review. Reader returns A@1 metadata and A@2 unresolved, no account action.

Original acceptance trace: `rust/crates/domains/banking/BANKING-ACCEPTANCE-157.md#j`. This is design qualification only; execution and owner acceptance remain NotRun.

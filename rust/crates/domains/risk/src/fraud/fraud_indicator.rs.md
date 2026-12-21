# Ownership

This file owns the fraud indicator contract for Risk `fraud`. The planned target `src/fraud/fraud_indicator.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 544.

Exact owning design pin: [rust/crates/domains/risk/RISK-DESIGN.md:544](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/risk/RISK-DESIGN.md#L544).

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Risk controls coordinate review and do not perform intrusive operations. Allegation, referral, remediation and proven effectiveness are distinct; unknown sampling cannot pass. For fraud indicator, check current audience and full evidence edition. Keep simulated, incomplete, approved and verified distinct; each owning service confirms its own effect.

**File-specific invariant:** An externally supplied risk-indicator label preserves its source, record edition and qualification status but never becomes a finding automatically.

# Integration

```text
authorized case observation and independently verified control results
   ↓
fraud indicator
   ↓
risk treatment review and individual owning services
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible fraud indicator work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ControlNotRun`, `TreatmentUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_id`, `control_edition`, `observation_id`, `treatment_ref`, `completion_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [R04](../../RISK-ACCEPTANCE-171.md#r04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** A synthetic donation report has indicator I reported twice. Reader shows one original indicator identity with pending review and no allegation or action.

Original acceptance trace: `rust/crates/domains/risk/RISK-ACCEPTANCE-171.md#r04`. This is design qualification only; execution and owner acceptance remain NotRun.

# Ownership

This file owns the collusion risk contract for Risk `fraud`. The planned target `src/fraud/collusion_risk.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 551.

Exact owning design pin: [rust/crates/domains/risk/RISK-DESIGN.md:551](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/risk/RISK-DESIGN.md#L551).

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Risk controls coordinate review and do not perform intrusive operations. Allegation, referral, remediation and proven effectiveness are distinct; unknown sampling cannot pass. For collusion risk, bind the fraud record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

**File-specific invariant:** A reviewed ordinary purchasing administrative risk reference is attributed to the assessor and edition, never infer coordination between individuals or assign wrongdoing.

# Integration

```text
authorized case observation and independently verified control results
   ↓
collusion risk
   ↓
risk treatment review and individual owning services
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible collusion risk work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two supplier expense reports share a label while independent assessment absent; reader has observation only, no relationship or finding.

Original acceptance trace: `rust/crates/domains/risk/RISK-ACCEPTANCE-171.md#r04`. This is design qualification only; execution and owner acceptance remain NotRun.

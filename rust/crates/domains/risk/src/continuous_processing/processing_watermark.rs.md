# Ownership

This file owns the processing watermark contract for Risk `continuous_processing`. The planned target `src/continuous_processing/processing_watermark.rs` appears in the [pinned master](../../RISK-DESIGN.md) at pinned source line 1015.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Risk controls coordinate review and do not perform intrusive operations. Allegation, referral, remediation and proven effectiveness are distinct; unknown sampling cannot pass. For processing watermark, bind the continuous processing record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

Advance the verified cursor only through a contiguous fully admitted owner sequence; a later event with an uncovered gap stays staged.

# Integration

```text
authorized case observation and independently verified control results
   ↓
processing watermark
   ↓
risk treatment review and individual owning services
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible processing watermark work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ControlNotRun`, `TreatmentUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_id`, `control_edition`, `observation_id`, `treatment_ref`, `completion_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Start at 40 and receive 41 and 43. Record 43 staged and cursor 41. After admitting 42, advance to 43 once with no reapplication of the effect for 41.

Original acceptance context: Apply [R04](../../RISK-ACCEPTANCE-171.md#r04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

# Ownership

This file owns the reporting profile contract for Compliance `regulatory_reporting`. The planned target `src/regulatory_reporting/reporting_profile.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at source line 1880.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Prepared, reviewed, validated, submitted and accepted are independently evidenced. Empty or partial scope is not complete compliance; signals are not submitted or enforced actions. Do not send actual reports or external communications. Keep reporting profile pinned to original source scope and time basis. Completeness, compatible numeric meaning and original owner references are required before promotion.

Reporting profiles keep applicable supplied record types, period basis and source revision separate.

# Integration

```text
authorized declarations and source-verified snapshots
   ↓
reporting profile
   ↓
qualified compliance reports and monitored status
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible reporting profile work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `SubmissionUnknown`, `AudienceDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeclarationId`, `Scope`, `ObservationCutoff`, `Snapshot`, `RuleEdition`, `ReviewEvidence`, `DeliveryReceipt`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A profile for quarter Q1 omits a required artifact; its coverage stays incomplete despite a newer profile.

Apply [R](../../COMPLIANCE-ACCEPTANCE-162.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

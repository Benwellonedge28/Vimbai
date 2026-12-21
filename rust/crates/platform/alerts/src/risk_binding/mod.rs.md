# Ownership

This file owns the risk binding module surface contract for Alerts `risk_binding`. The planned target `src/risk_binding/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1480.

Exact owning design pin: [rust/crates/platform/alerts/ALERTS-DESIGN.md:1470](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/alerts/ALERTS-DESIGN.md#L1470).

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. Expose the mapped local interfaces: `anomaly_reference.rs`, `exposure_signal.rs`, `fraud_assessment_reference.rs`, `fraud_evidence.rs`, `fraud_severity_binding.rs`, `fraud_signal.rs`, `risk_assessment_reference.rs`, `risk_evidence.rs`, `risk_freshness.rs`, `risk_observation.rs`, `risk_severity_binding.rs`, `risk_threshold_binding.rs`, `suspicious_activity_reference.rs`, `transaction_velocity_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Risk-binding facade lists the seven named observation/reference families, without converting a signal into a confirmed finding or initiating an action. Direct owner-local child contracts: `exposure_signal.rs.md`, `risk_assessment_reference.rs.md`, `risk_evidence.rs.md`, `risk_freshness.rs.md`, `risk_observation.rs.md`, `risk_severity_binding.rs.md`, `risk_threshold_binding.rs.md`.

# Integration

```text
approved rule and allowed evidence projection
   ↓
risk binding module surface
   ↓
review, policy owners and authorized metrics
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible risk binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A05](../../ALERTS-ACCEPTANCE-169.md#a05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock risk observations share severity text but refer to distinct assessment editions; the catalogue retains both without claiming confirmed risk finding.

Original acceptance trace: `rust/crates/platform/alerts/ALERTS-ACCEPTANCE-169.md#a05`. This is design qualification only; execution and owner acceptance remain NotRun.

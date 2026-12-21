# Ownership

This file owns the social module surface contract for Risk `social`. The planned target `src/social/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 664.

Exact owning design pin: [rust/crates/domains/risk/RISK-DESIGN.md:664](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/risk/RISK-DESIGN.md#L664).

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Separate reviewed business observations from conclusions. Do not infer legal compliance, causal impact or approval from a classification label or missed evidence. Expose the mapped local interfaces: `community_impact_risk.rs`, `health_and_safety_risk.rs`, `human_rights_risk.rs`, `social_risk.rs`, `social_risk_monitoring.rs`, `workforce_risk.rs`. Importing the module commits nothing and changes no authority.

**File-specific invariant:** Inert owner-local facade preserves opaque supplied social/safety review descriptors and original observation scope, no health data or actual safeguarding action. Import changes no financial or authority state. Exact direct Rust planned child contracts: social_risk.rs, workforce_risk.rs, health_and_safety_risk.rs, community_impact_risk.rs, human_rights_risk.rs, social_risk_monitoring.rs. Direct owner-local child contracts: `community_impact_risk.rs.md`, `health_and_safety_risk.rs.md`, `human_rights_risk.rs.md`, `social_risk.rs.md`, `social_risk_monitoring.rs.md`, `workforce_risk.rs.md`.

# Integration

```text
authorized business and impact observations
   ↓
social module surface
   ↓
scoped qualitative review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible social module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `ClassificationUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `classification_ref`, `scope_id`, `scenario_basis`, `evidence_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [R03](../../RISK-ACCEPTANCE-171.md#r03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy safety reviews share category label but distinct source observation IDs and coverage. Reader metadata only, no assessment.

Original acceptance trace: `rust/crates/domains/risk/RISK-ACCEPTANCE-171.md#r03`. This is design qualification only; execution and owner acceptance remain NotRun.

# Ownership

This file owns the sovereign module surface contract for Risk `sovereign`. The planned target `src/sovereign/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 673.

Exact repository placement verified against pinned master line 673; planned design only, not implementation evidence.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Separate reviewed business observations from conclusions. Do not infer legal compliance, causal impact or approval from a classification label or missed evidence. Expose the mapped local interfaces: `contingent_public_liability_risk.rs`, `country_risk.rs`, `currency_crisis_risk.rs`, `demographic_fiscal_risk.rs`, `fiscal_risk.rs`, `political_risk.rs`, `public_debt_risk.rs`, `public_service_disruption_risk.rs`, `sovereign_credit_risk.rs`, `sovereign_risk.rs`, `sovereign_risk_monitoring.rs`. Importing the module commits nothing and changes no authority.

Reconciliation rule: Keep public-debt observation separate from fiscal, currency and public service continuity evidence at a specified cutoff; no policy selection follows. Exact direct descriptors: contingent_public_liability_risk.rs, country_risk.rs, currency_crisis_risk.rs, demographic_fiscal_risk.rs, fiscal_risk.rs, political_risk.rs, public_debt_risk.rs, public_service_disruption_risk.rs, sovereign_credit_risk.rs, sovereign_risk.rs, sovereign_risk_monitoring.rs.

# Integration

```text
authorized business and impact observations
   ↓
sovereign module surface
   ↓
scoped qualitative review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible sovereign module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `ClassificationUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `classification_ref`, `scope_id`, `scenario_basis`, `evidence_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two country-level source reports share a publication date but one public debt cutoff is stale; return independent evidence coverage without asserting a current combined result.

Apply [R03](../../RISK-ACCEPTANCE-171.md#r03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

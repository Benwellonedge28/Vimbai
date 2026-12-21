# Ownership

This file owns the public enterprises module surface contract for Public Finance `public_enterprises`. Planned target `src/public_enterprises/mod.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 2055. No Rust crate exists here at this pin.

Exact repository placement verified against pinned master line 2055; planned design only, not implementation evidence.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Keep selection, award, acceptance, contractual change, physical handover and asset recognition separate. Source owners retain custody, measurement, contract, project and asset decisions; an appraisal or concession reference cannot grant transfers or execute an award. Expose these declared child interfaces: `capital_injection_reference.rs`, `dividend_policy_reference.rs`, `dividend_revenue_reference.rs`, `enterprise_financial_snapshot.rs`, `enterprise_fiscal_risk_reference.rs`, `enterprise_reference.rs`, `government_control_evidence.rs`, `government_guarantee_reference.rs`, `government_loan_reference.rs`, `government_ownership_reference.rs`, `performance_agreement_reference.rs`, `public_service_mandate.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect.

Reconciliation rule: State ownership references, enterprise snapshots and reviewed obligations retain independent provenance. Direct owner-local children: enterprise_reference.rs, government_ownership_reference.rs, government_control_evidence.rs, public_service_mandate.rs, dividend_policy_reference.rs, dividend_revenue_reference.rs, capital_injection_reference.rs, government_loan_reference.rs, government_guarantee_reference.rs, enterprise_financial_snapshot.rs, enterprise_fiscal_risk_reference.rs, performance_agreement_reference.rs, verification.rs.

# Integration

```text
qualified award, contract, project and asset records
   ↓
public enterprises module surface
   ↓
public resource oversight and evidence intake
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible public enterprises module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EvidenceMissing`, `MilestoneUnaccepted`, `AuthorityMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AssetOrContractId`, `AuthorityId`, `MilestoneId`, `Revision`, `PhysicalStatus`, `AcceptanceRef`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Enterprise E has a reviewed snapshot and an unrelated guarantee candidate in the same fiscal year; snapshot cannot prove an issued guarantee.

Apply [H](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#h) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

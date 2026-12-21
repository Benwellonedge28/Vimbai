<!-- Src Natural Resources module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named natural resources module interfaces, including `extraction_authority_reference.rs`, `intergenerational_resource_policy.rs`, `resource_classification.rs`, `resource_depletion_reference.rs`, `resource_ownership_reference.rs`, `resource_reference.rs`, `resource_reserve_reference.rs`, `resource_revenue_reference.rs`, `resource_valuation_reference.rs`, `restoration_obligation_reference.rs`. The pinned owner design declares `src/natural_resources/mod.rs` at line 2035.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep selection, award, acceptance, contractual change, physical handover and asset recognition separate. Source owners retain custody, measurement, contract, project and asset decisions; an appraisal or concession reference cannot grant transfers or execute an award. Expose these declared child interfaces: `extraction_authority_reference.rs`, `intergenerational_resource_policy.rs`, `resource_classification.rs`, `resource_depletion_reference.rs`, `resource_ownership_reference.rs`, `resource_reference.rs`, `resource_reserve_reference.rs`, `resource_revenue_reference.rs`, `resource_valuation_reference.rs`, `restoration_obligation_reference.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Expose each previously verified child interface only in its declared role: `extraction_authority_reference.rs`, `intergenerational_resource_policy.rs`, `resource_classification.rs`, `resource_depletion_reference.rs`, `resource_ownership_reference.rs`, `resource_reference.rs`, `resource_reserve_reference.rs`, `resource_revenue_reference.rs`, `resource_valuation_reference.rs`, `restoration_obligation_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified award, contract, project and asset records
   ↓
Src Natural Resources module boundary
   ↓
public resource oversight and evidence intake
~~~

# Scalability

No semantic limit is imposed on eligible natural resources module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EvidenceMissing`, `MilestoneUnaccepted`, `AuthorityMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AssetOrContractId`, `AuthorityId`, `MilestoneId`, `Revision`, `PhysicalStatus`, `AcceptanceRef`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Three of four milestones are approved but only two have accepted completion evidence. Qualify only two completions; no asset handover, payable or disposal is inferred. In a synthetic composition fixture, import each previously qualified child (`extraction_authority_reference.rs`, `intergenerational_resource_policy.rs`, `resource_classification.rs`, `resource_depletion_reference.rs`, `resource_ownership_reference.rs`, `resource_reference.rs`, `resource_reserve_reference.rs`, `resource_revenue_reference.rs`, `resource_valuation_reference.rs`, `restoration_obligation_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

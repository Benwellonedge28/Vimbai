<!-- Src Concessions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `concession_authority.rs`, `concession_expiry.rs`, `concession_mandate.rs`, `concession_performance_reference.rs`, `concession_reference.rs`, `concession_revenue_reference.rs`, `government_obligation_reference.rs`, `public_resource_reference.rs`, `renewal_authority.rs`. The pinned owner design declares `src/concessions/mod.rs` at line 1936.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep selection, award, acceptance, contractual change, physical handover and asset recognition separate. Source owners retain custody, measurement, contract, project and asset decisions; an appraisal or concession reference cannot grant transfers or execute an award. Expose these declared child interfaces: `concession_authority.rs`, `concession_expiry.rs`, `concession_mandate.rs`, `concession_performance_reference.rs`, `concession_reference.rs`, `concession_revenue_reference.rs`, `government_obligation_reference.rs`, `public_resource_reference.rs`, `reconciliation.rs`, `renewal_authority.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `concession_authority.rs`, `concession_expiry.rs`, `concession_mandate.rs`, `concession_performance_reference.rs`, `concession_reference.rs`, `concession_revenue_reference.rs`, `government_obligation_reference.rs`, `public_resource_reference.rs`, `renewal_authority.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified award, contract, project and asset records
   ↓
Src Concessions interface composition
   ↓
public resource oversight and evidence intake
~~~

# Scalability

No semantic limit is imposed on eligible concessions module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EvidenceMissing`, `MilestoneUnaccepted`, `AuthorityMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AssetOrContractId`, `AuthorityId`, `MilestoneId`, `Revision`, `PhysicalStatus`, `AcceptanceRef`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Three of four milestones are approved but only two have accepted completion evidence. Qualify only two completions; no asset handover, payable or disposal is inferred. For this module, compare closure over `concession_authority.rs`, `concession_expiry.rs`, `concession_mandate.rs`, `concession_performance_reference.rs`, `concession_reference.rs`, `concession_revenue_reference.rs`, `government_obligation_reference.rs`, `public_resource_reference.rs`, `renewal_authority.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

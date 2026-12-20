<!-- Src Public Assets interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acquisition_authority.rs`, `asset_condition_reference.rs`, `asset_maintenance_requirement.rs`, `asset_reference.rs`, `asset_transfer_authority.rs`, `asset_utilisation_reference.rs`, `asset_valuation_reference.rs`, `custodial_authority.rs`, `disposal_authority.rs`, `public_asset_classification.rs`, `public_asset_mandate.rs`, `public_use_restriction.rs`, `reconciliation.rs`. The pinned owner design declares `src/public_assets/mod.rs` at line 1996.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep selection, award, acceptance, contractual change, physical handover and asset recognition separate. Source owners retain custody, measurement, contract, project and asset decisions; an appraisal or concession reference cannot grant transfers or execute an award. Expose these declared child interfaces: `acquisition_authority.rs`, `asset_condition_reference.rs`, `asset_maintenance_requirement.rs`, `asset_reference.rs`, `asset_transfer_authority.rs`, `asset_utilisation_reference.rs`, `asset_valuation_reference.rs`, `custodial_authority.rs`, `disposal_authority.rs`, `public_asset_classification.rs`, `public_asset_mandate.rs`, `public_use_restriction.rs`, `reconciliation.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `acquisition_authority.rs`, `asset_condition_reference.rs`, `asset_maintenance_requirement.rs`, `asset_reference.rs`, `asset_transfer_authority.rs`, `asset_utilisation_reference.rs`, `asset_valuation_reference.rs`, `custodial_authority.rs`, `disposal_authority.rs`, `public_asset_classification.rs`, `public_asset_mandate.rs`, `public_use_restriction.rs`, `reconciliation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified award, contract, project and asset records
   ↓
Src Public Assets interface composition
   ↓
public resource oversight and evidence intake
~~~

# Scalability

No semantic limit is imposed on eligible public assets module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EvidenceMissing`, `MilestoneUnaccepted`, `AuthorityMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AssetOrContractId`, `AuthorityId`, `MilestoneId`, `Revision`, `PhysicalStatus`, `AcceptanceRef`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Three of four milestones are approved but only two have accepted completion evidence. Qualify only two completions; no asset handover, payable or disposal is inferred. For this module, compare closure over `acquisition_authority.rs`, `asset_condition_reference.rs`, `asset_maintenance_requirement.rs`, `asset_reference.rs`, `asset_transfer_authority.rs`, `asset_utilisation_reference.rs`, `asset_valuation_reference.rs`, `custodial_authority.rs`, `disposal_authority.rs`, `public_asset_classification.rs`, `public_asset_mandate.rs`, `public_use_restriction.rs`, `reconciliation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

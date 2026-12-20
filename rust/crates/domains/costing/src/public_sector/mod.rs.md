<!-- Src Public Sector interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cost_recovery_analysis.rs`, `government_department_cost.rs`, `infrastructure_service_cost.rs`, `public_cost_reconciliation.rs`, `public_programme_cost.rs`, `public_project_cost.rs`, `public_resource_consumption.rs`, `public_sector_costing_profile.rs`, `public_sector_efficiency.rs`, `public_service_cost.rs`, `public_service_unit_cost.rs`. The pinned owner design declares `src/public_sector/mod.rs` at line 2486.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A sector profile declares its source references, approved owner and cost basis without granting authority over the sector or hiding missing data. Apply privacy policy to references that can expose person-level data. Declare only these mapped child interfaces: `cost_recovery_analysis.rs`, `government_department_cost.rs`, `infrastructure_service_cost.rs`, `public_cost_reconciliation.rs`, `public_programme_cost.rs`, `public_project_cost.rs`, `public_resource_consumption.rs`, `public_sector_costing_profile.rs`, `public_sector_efficiency.rs`, `public_service_cost.rs`, `public_service_unit_cost.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `cost_recovery_analysis.rs`, `government_department_cost.rs`, `infrastructure_service_cost.rs`, `public_cost_reconciliation.rs`, `public_programme_cost.rs`, `public_project_cost.rs`, `public_resource_consumption.rs`, `public_sector_costing_profile.rs`, `public_sector_efficiency.rs`, `public_service_cost.rs`, `public_service_unit_cost.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
industry profile and qualified source inputs
   ↓
Src Public Sector interface composition
   ↓
sector-specific cost object consumers
~~~

# Scalability

No semantic limit is imposed on legitimate public sector module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UnsupportedProfile`, `ScopeMismatch`, `ReferenceMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ProfileId`, `ProfileRevision`, `Scope`, `CostObjectId`, `Unit`, `Currency`, `SourceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Run the same qualified USD 20 source in two eligible profile fixtures with different report presentation. The presentation differs but source ID, exact input and ownership remain unchanged. For this module, compare closure over `cost_recovery_analysis.rs`, `government_department_cost.rs`, `infrastructure_service_cost.rs`, `public_cost_reconciliation.rs`, `public_programme_cost.rs`, `public_project_cost.rs`, `public_resource_consumption.rs`, `public_sector_costing_profile.rs`, `public_sector_efficiency.rs`, `public_service_cost.rs`, `public_service_unit_cost.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

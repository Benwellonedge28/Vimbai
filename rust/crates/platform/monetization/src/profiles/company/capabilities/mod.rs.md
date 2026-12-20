<!-- Src Profiles Company Capabilities module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named capabilities module interfaces, including `consolidation.rs`, `corporate_accounting.rs`, `costing.rs`, `dividends.rs`, `financial_reporting.rs`, `inventory.rs`, `mapping.rs`, `payroll.rs`, `procurement.rs`, `share_capital.rs`, `shareholders.rs`, `subsidiaries.rs`, `taxation.rs`, `treasury.rs`. The pinned owner design declares `src/profiles/company/capabilities/mod.rs` at line 836.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Plans are profile-scoped data; preserve stable plan and Book IDs without hardcoding a consumer. Personal Basic provides local records, essential statements, backup and export, not budgeting, analysis or managed cloud. Expose the mapped local interfaces: `consolidation.rs`, `corporate_accounting.rs`, `costing.rs`, `dividends.rs`, `enterprise_integrations.rs`, `financial_reporting.rs`, `inventory.rs`, `manufacturing.rs`, `mapping.rs`, `payroll.rs`, `procurement.rs`, `share_capital.rs`, `shareholders.rs`, `subsidiaries.rs`, `taxation.rs`, `treasury.rs`. Importing has no payment, authority, activation or execution side effects. Expose each previously verified child interface only in its declared role: `consolidation.rs`, `corporate_accounting.rs`, `costing.rs`, `dividends.rs`, `financial_reporting.rs`, `inventory.rs`, `mapping.rs`, `payroll.rs`, `procurement.rs`, `share_capital.rs`, `shareholders.rs`, `subsidiaries.rs`, `taxation.rs`, `treasury.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved Book profile and plan catalogue
   ↓
Src Profiles Company Capabilities module boundary
   ↓
book-scoped commercial choice and Capabilities
~~~

# Scalability

No semantic limit is imposed on eligible profiles / company / capabilities module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `PlanNotOffered`, `CatalogueStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `book_id`, `plan_id`, `catalogue_edition`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. With Household active show only its offers; switching to Personal Basic does not present Household prices or activate budgeting or cloud backup. In a synthetic composition fixture, import each previously qualified child (`consolidation.rs`, `corporate_accounting.rs`, `costing.rs`, `dividends.rs`, `financial_reporting.rs`, `inventory.rs`, `mapping.rs`, `payroll.rs`, `procurement.rs`, `share_capital.rs`, `shareholders.rs`, `subsidiaries.rs`, `taxation.rs`, `treasury.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

<!-- Sustainable interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped sustainable public surface, including assessment_reference.rs, certification_reference.rs, circular_economy_criteria.rs, emissions_reference.rs, environmental_criteria.rs, lifecycle_cost_reference.rs, responsible_sourcing.rs, social_criteria.rs, supplier_declaration.rs, sustainability_requirements.rs. The pinned owner design declares `src/sustainable/mod.rs` at line 1813.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. Expose the mapped child interfaces: `assessment_reference.rs`, `certification_reference.rs`, `circular_economy_criteria.rs`, `emissions_reference.rs`, `environmental_criteria.rs`, `lifecycle_cost_reference.rs`, `recycled_material_requirements.rs`, `responsible_sourcing.rs`, `social_criteria.rs`, `supplier_declaration.rs`, `sustainability_requirements.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
qualified purchase, supplier and dispute records
   ↓
Sustainable interface boundary
   ↓
reviewable procurement performance and case views
~~~

# Scalability

No semantic limit is imposed on eligible sustainable module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Supplier performance sees 10 dispatches but only seven confirmed receipts; receipt completion uses its own denominator and evidence. A risk signal cannot suspend or award a supplier. For sustainable, use the following isolated fixture assertion: Import the named documented public surface for assessment_reference.rs, certification_reference.rs, circular_economy_criteria.rs, emissions_reference.rs, environmental_criteria.rs, lifecycle_cost_reference.rs, responsible_sourcing.rs, social_criteria.rs, supplier_declaration.rs, sustainability_requirements.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.

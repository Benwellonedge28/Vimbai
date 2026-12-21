<!-- Src Products interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `product_approval.rs`, `product_availability.rs`, `product_catalogue.rs`, `product_configuration.rs`, `product_definition.rs`, `product_eligibility.rs`, `product_history.rs`, `product_publication.rs`, `product_version.rs`, `product_withdrawal.rs`. The pinned owner design declares `src/products/mod.rs` at line 288.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Product terms and party roles are versioned separately; an identity match does not prove policyholder or beneficiary authority. Expose only mapped local interfaces: `product_approval.rs`, `product_availability.rs`, `product_catalogue.rs`, `product_configuration.rs`, `product_definition.rs`, `product_eligibility.rs`, `product_history.rs`, `product_publication.rs`, `product_version.rs`, `product_withdrawal.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `product_approval.rs`, `product_availability.rs`, `product_catalogue.rs`, `product_configuration.rs`, `product_definition.rs`, `product_eligibility.rs`, `product_history.rs`, `product_publication.rs`, `product_version.rs`, `product_withdrawal.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved product catalogue and scoped party references
   ↓
Src Products interface composition
   ↓
policy admission
~~~

# Scalability

No semantic limit is imposed on eligible products module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownProductEdition`, `PartyScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `product_edition`, `party_role`, `policy_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An agent for Book A references the same party in Book B; admission refuses the role without creating a policy or disclosing Book B. For this module, compare closure over `product_approval.rs`, `product_availability.rs`, `product_catalogue.rs`, `product_configuration.rs`, `product_definition.rs`, `product_eligibility.rs`, `product_history.rs`, `product_publication.rs`, `product_version.rs`, `product_withdrawal.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

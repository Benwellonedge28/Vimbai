<!-- Src Profiles module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named profiles module interfaces, including `commercial.rs`, `community.rs`, `custom_profile.rs`, `household.rs`, `insurance_profile.rs`, `insurer.rs`, `intermediary.rs`, `mutual_insurer.rs`, `personal.rs`, `policyholder.rs`, `public_sector.rs`, `reinsurer.rs`, `sole_trader.rs`. The pinned owner design declares `src/profiles/mod.rs` at line 1134.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Product terms and party roles are versioned separately; an identity match does not prove policyholder or beneficiary authority. Expose only mapped local interfaces: `commercial.rs`, `community.rs`, `custom_profile.rs`, `household.rs`, `insurance_profile.rs`, `insurer.rs`, `intermediary.rs`, `mutual_insurer.rs`, `personal.rs`, `policyholder.rs`, `public_sector.rs`, `reinsurer.rs`, `sole_trader.rs`. Importing the module does not advance a business state. Expose each previously verified child interface only in its declared role: `commercial.rs`, `community.rs`, `custom_profile.rs`, `household.rs`, `insurance_profile.rs`, `insurer.rs`, `intermediary.rs`, `mutual_insurer.rs`, `personal.rs`, `policyholder.rs`, `public_sector.rs`, `reinsurer.rs`, `sole_trader.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved product catalogue and scoped party references
   ↓
Src Profiles module boundary
   ↓
policy admission
~~~

# Scalability

No semantic limit is imposed on eligible profiles module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownProductEdition`, `PartyScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `product_edition`, `party_role`, `policy_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An agent for Book A references the same party in Book B; admission refuses the role without creating a policy or disclosing Book B. In a synthetic composition fixture, import each previously qualified child (`commercial.rs`, `community.rs`, `custom_profile.rs`, `household.rs`, `insurance_profile.rs`, `insurer.rs`, `intermediary.rs`, `mutual_insurer.rs`, `personal.rs`, `policyholder.rs`, `public_sector.rs`, `reinsurer.rs`, `sole_trader.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

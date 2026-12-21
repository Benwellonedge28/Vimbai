<!-- Src Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `beneficial_ownership.rs`, `conditional_ownership.rs`, `custom_categories.rs`, `direct_ownership.rs`, `economic_ownership.rs`, `fiduciary_ownership.rs`, `indirect_ownership.rs`, `joint_ownership.rs`, `legal_ownership.rs`, `restricted_ownership.rs`, `taxonomy.rs`. The pinned owner design declares `src/classification/mod.rs` at line 236.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `beneficial_ownership`, `conditional_ownership`, `custom_categories`, `direct_ownership`, `economic_ownership`, `fiduciary_ownership`, `indirect_ownership`, `joint_ownership`, `legal_ownership`, `restricted_ownership`, `taxonomy`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Expose each previously verified child interface only in its declared role: `beneficial_ownership.rs`, `conditional_ownership.rs`, `custom_categories.rs`, `direct_ownership.rs`, `economic_ownership.rs`, `fiduciary_ownership.rs`, `indirect_ownership.rs`, `joint_ownership.rs`, `legal_ownership.rs`, `restricted_ownership.rs`, `taxonomy.rs`. Importing the group dispatches no work.

# Integration

~~~text
Qualified title, rights and control evidence
   ↓
Src Classification module boundary
   ↓
Ownership classifications
~~~

# Scalability

No semantic limit is imposed on eligible classification records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by object identity, qualified class, effective start and scoped ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Reserve effect under expected revision, release locks before remote checks, and require canonical exact arithmetic.

# Errors

Use typed InvalidScope / StaleRevision / MissingAuthority / InvalidQuantity outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `interest_ref`, `classification`, `basis`, `as_of`, `edition`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Identity and ownership scope (NotRun). Two unrelated issuers use the same class label and two holders use the same name. Register 100 units in each exact issuer/class with stable IDs. An approval from the other issuer or a Book user role cannot commit a transfer. A same-owner profile change preserves historical IDs and grants no access; test across Personal, Household, Community, Hustle, Sole Trader and Company. In a synthetic composition fixture, import each previously qualified child (`beneficial_ownership.rs`, `conditional_ownership.rs`, `custom_categories.rs`, `direct_ownership.rs`, `economic_ownership.rs`, `fiduciary_ownership.rs`, `indirect_ownership.rs`, `joint_ownership.rs`, `legal_ownership.rs`, `restricted_ownership.rs`, `taxonomy.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

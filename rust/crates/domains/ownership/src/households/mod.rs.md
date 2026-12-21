<!-- Src Households interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `contribution_reference.rs`, `household_interest.rs`, `joint_property.rs`, `matrimonial_interest.rs`, `ownership_separation.rs`, `separate_property.rs`. The pinned owner design declares `src/households/mod.rs` at line 435.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `contribution_reference`, `household_interest`, `joint_property`, `matrimonial_interest`, `ownership_separation`, `separate_property`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Verify the declared composition of these previously qualified child contracts: `contribution_reference.rs`, `household_interest.rs`, `joint_property.rs`, `matrimonial_interest.rs`, `ownership_separation.rs`, `separate_property.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified household and individual records
   ↓
Src Households interface composition
   ↓
Ownership household presentation
~~~

# Scalability

No semantic limit is imposed on eligible households records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by applicable source edition, role, effective period and scoped owner ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Minimize retained personal data and keep independent authority receipts separated from upstream proposals.

# Errors

Use typed WrongCapacity / MissingOwnerReceipt / Disputed / UnresolvedQualification outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `household_ref`, `interest_ref`, `capacity`, `period`, `source_ref`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Independent custody and succession evidence (NotRun). For a qualified 60-unit pooled position, owner confirms identifiable interests of 25 and 20; remaining 15 stays unassigned, not distributed equally. A succession authorization affecting 10 units of the first interest creates no Book grant, distribution payment or title change without its own receipts. Independently approved restriction remains tied to qualified inherited units. For this module, compare closure over `contribution_reference.rs`, `household_interest.rs`, `joint_property.rs`, `matrimonial_interest.rs`, `ownership_separation.rs`, `separate_property.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

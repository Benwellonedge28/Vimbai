<!-- Src Collective interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `collective_distribution.rs`, `collective_property.rs`, `common_property.rs`, `community_ownership.rs`, `cooperative_ownership.rs`, `member_interest.rs`, `membership_changes.rs`. The pinned owner design declares `src/collective/mod.rs` at line 444.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `collective_distribution`, `collective_property`, `common_property`, `community_ownership`, `cooperative_ownership`, `member_interest`, `membership_changes`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Verify the declared composition of these previously qualified child contracts: `collective_distribution.rs`, `collective_property.rs`, `common_property.rs`, `community_ownership.rs`, `cooperative_ownership.rs`, `member_interest.rs`, `membership_changes.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Community or cooperative owner decisions
   ↓
Src Collective interface composition
   ↓
Ownership collective register
~~~

# Scalability

No semantic limit is imposed on eligible collective records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by applicable source edition, role, effective period and scoped owner ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Minimize retained personal data and keep independent authority receipts separated from upstream proposals.

# Errors

Use typed WrongCapacity / MissingOwnerReceipt / Disputed / UnresolvedQualification outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `group_ref`, `member_ref`, `interest_ref`, `ratio_basis`, `edition`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Independent custody and succession evidence (NotRun). For a qualified 60-unit pooled position, owner confirms identifiable interests of 25 and 20; remaining 15 stays unassigned, not distributed equally. A succession authorization affecting 10 units of the first interest creates no Book grant, distribution payment or title change without its own receipts. Independently approved restriction remains tied to qualified inherited units. For this module, compare closure over `collective_distribution.rs`, `collective_property.rs`, `common_property.rs`, `community_ownership.rs`, `cooperative_ownership.rs`, `member_interest.rs`, `membership_changes.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

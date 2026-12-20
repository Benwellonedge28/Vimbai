<!-- Src Corporate Corporate Actions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptance.rs`, `bonus_issue.rs`, `buyback.rs`, `cancellation.rs`, `conversion.rs`, `dilution.rs`, `entitlement.rs`, `redemption.rs`, `renunciation.rs`, `reverse_split.rs`, `rights_issue.rs`, `share_split.rs`. The pinned owner design declares `src/corporate/corporate_actions/mod.rs` at line 388.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `acceptance`, `bonus_issue`, `buyback`, `cancellation`, `conversion`, `dilution`, `entitlement`, `redemption`, `renunciation`, `reverse_split`, `rights_issue`, `share_split`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Verify the declared composition of these previously qualified child contracts: `acceptance.rs`, `bonus_issue.rs`, `buyback.rs`, `cancellation.rs`, `conversion.rs`, `dilution.rs`, `entitlement.rs`, `redemption.rs`, `renunciation.rs`, `reverse_split.rs`, `rights_issue.rs`, `share_split.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Issuer-approved corporate action and register snapshot
   ↓
Src Corporate Corporate Actions interface composition
   ↓
Ownership entitlement execution
~~~

# Scalability

No semantic limit is imposed on eligible corporate/corporate actions records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective record date, action edition and original scoped movement ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stage authorized quantities under atomic claim checks; publish only accepted state and release unused reservations on definite rejection.

# Errors

Use typed InsufficientEligibleUnits / ChangedIntent / AuthorityDenied / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `action_ref`, `class_ref`, `record_date`, `entitlement_ref`, `expected_revision`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Exact corporate actions and legacy compatibility (NotRun). Against an entitlement of ten units, record a qualified renunciation of four. Let two concurrent requests try to accept six and seven units: reject seven even if it arrives first; accept six once. At cutover, retain the legacy API’s documented response but never promote its permitted excessive acceptance or one-per-renunciation result as qualified. A valid 2-for-1 split of ten units yields twenty, with a new declared quantity basis and unchanged historical edition. For this module, compare closure over `acceptance.rs`, `bonus_issue.rs`, `buyback.rs`, `cancellation.rs`, `conversion.rs`, `dilution.rs`, `entitlement.rs`, `redemption.rs`, `renunciation.rs`, `reverse_split.rs`, `rights_issue.rs`, `share_split.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

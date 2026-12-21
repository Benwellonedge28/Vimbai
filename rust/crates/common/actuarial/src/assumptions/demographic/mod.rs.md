<!-- Src Assumptions Demographic interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `dependants.rs`, `disability.rs`, `fertility.rs`, `longevity.rs`, `migration.rs`, `mortality.rs`, `recovery.rs`, `retirement.rs`, `withdrawal.rs`. The pinned owner design declares `src/assumptions/demographic/mod.rs` at line 412.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `dependants`, `disability`, `fertility`, `longevity`, `migration`, `mortality`, `recovery`, `retirement`, `withdrawal`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `dependants.rs`, `disability.rs`, `fertility.rs`, `longevity.rs`, `migration.rs`, `mortality.rs`, `recovery.rs`, `retirement.rs`, `withdrawal.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved de-identified aggregate cohorts
   ↓
Src Assumptions Demographic interface composition
   ↓
Actuarial experience inputs
~~~

# Scalability

No semantic limit is imposed on valid assumptions/demographic records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scope, cohort edition and stable aggregate input identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use only qualified aggregate inputs and bound memory, with no personal data ingestion or vague fitted defaults.

# Errors

Use typed InputMissing / ScopeMismatch / UnsupportedCohort / PrecisionUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `cohort_ref`, `assumption_ref`, `period`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Qualified aggregate assumptions and scope (NotRun). Two externally approved synthetic exposure cohorts use identical display labels but distinct scope IDs and valuation dates. An assumption approved for one cannot qualify the other. Weighted aggregation retains the uncovered portion explicitly, never assigning a missing driver zero or normalizing by default. A user profile does not create actuarial approval, entitlement or access. For this module, compare closure over `dependants.rs`, `disability.rs`, `fertility.rs`, `longevity.rs`, `migration.rs`, `mortality.rs`, `recovery.rs`, `retirement.rs`, `withdrawal.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

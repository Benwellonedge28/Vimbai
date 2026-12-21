<!-- Src Identity interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assumption_id.rs`, `assumption_version.rs`, `cohort_id.rs`, `evidence_reference.rs`, `model_id.rs`, `model_version.rs`, `projection_id.rs`, `scenario_id.rs`, `table_id.rs`, `table_version.rs`. The pinned owner design declares `src/identity/mod.rs` at line 369.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `assumption_id`, `assumption_version`, `cohort_id`, `evidence_reference`, `model_id`, `model_version`, `projection_id`, `scenario_id`, `table_id`, `table_version`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `assumption_id.rs`, `assumption_version.rs`, `cohort_id.rs`, `evidence_reference.rs`, `model_id.rs`, `model_version.rs`, `projection_id.rs`, `scenario_id.rs`, `table_id.rs`, `table_version.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified actuarial source references
   ↓
Src Identity interface composition
   ↓
Stable model and run identities
~~~

# Scalability

No semantic limit is imposed on valid identity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scope, cohort edition and stable aggregate input identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use only qualified aggregate inputs and bound memory, with no personal data ingestion or vague fitted defaults.

# Errors

Use typed InputMissing / ScopeMismatch / UnsupportedCohort / PrecisionUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `namespace`, `id`, `edition`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Qualified aggregate assumptions and scope (NotRun). Two externally approved synthetic exposure cohorts use identical display labels but distinct scope IDs and valuation dates. An assumption approved for one cannot qualify the other. Weighted aggregation retains the uncovered portion explicitly, never assigning a missing driver zero or normalizing by default. A user profile does not create actuarial approval, entitlement or access. For this module, compare closure over `assumption_id.rs`, `assumption_version.rs`, `cohort_id.rs`, `evidence_reference.rs`, `model_id.rs`, `model_version.rs`, `projection_id.rs`, `scenario_id.rs`, `table_id.rs`, `table_version.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

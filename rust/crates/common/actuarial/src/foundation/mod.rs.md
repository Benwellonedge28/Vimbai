<!-- Src Foundation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `actuarial_result.rs`, `actuarial_status.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 357.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `actuarial_calculation`, `actuarial_capabilities`, `actuarial_constraints`, `actuarial_context`, `actuarial_limitations`, `actuarial_method`, `actuarial_request`, `actuarial_result`, `actuarial_status`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `actuarial_result.rs`, `actuarial_status.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Pure scoped calculation requests
   ↓
Src Foundation interface composition
   ↓
Actuarial foundations
~~~

# Scalability

No semantic limit is imposed on valid foundation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scope, cohort edition and stable aggregate input identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use only qualified aggregate inputs and bound memory, with no personal data ingestion or vague fitted defaults.

# Errors

Use typed InputMissing / ScopeMismatch / UnsupportedCohort / PrecisionUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `request_ref`, `model_ref`, `basis`, `version`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Qualified aggregate assumptions and scope (NotRun). Two externally approved synthetic exposure cohorts use identical display labels but distinct scope IDs and valuation dates. An assumption approved for one cannot qualify the other. Weighted aggregation retains the uncovered portion explicitly, never assigning a missing driver zero or normalizing by default. A user profile does not create actuarial approval, entitlement or access. For this module, compare closure over `actuarial_result.rs`, `actuarial_status.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

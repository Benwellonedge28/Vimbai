<!-- Actuarial Capabilities completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the actuarial capabilities contract in Actuarial `foundation`. The pinned owner design declares `src/foundation/actuarial_capabilities.rs` at line 364.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Declare supported population/formula domains, never default beyond coverage. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Pure scoped calculation requests
   ↓
Actuarial Capabilities completeness evidence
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

**Proposed; NotRun.** Qualified aggregate assumptions and scope (NotRun). Two externally approved synthetic exposure cohorts use identical display labels but distinct scope IDs and valuation dates. An assumption approved for one cannot qualify the other. Weighted aggregation retains the uncovered portion explicitly, never assigning a missing driver zero or normalizing by default. A user profile does not create actuarial approval, entitlement or access. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `request_ref`, `model_ref`, `basis` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.

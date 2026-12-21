<!-- Src Recommendations interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the Recommendations composition surface at [pinned Audit design](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2521): `recommendation.rs`, `recommendation_objective.rs`, `recommendation_evidence.rs`, `recommendation_priority.rs`, `recommended_action.rs`, `alternative_action.rs`, `recommendation_acceptance.rs`, `recommendation_revision.rs`. It does not re-export Remediation child contracts.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose only the declared Recommendations roles at their original scope and evidence edition. Keep planned and verified interfaces separate. A missing child remains incomplete; it cannot be supplied by a sibling. Import does not create engagements, grant authority, dispatch work or write records.

# Integration

~~~text
qualified procedure exceptions and assigned management responses
   ↓
Src Recommendations interface composition
   ↓
independent remediation review
~~~

# Scalability

No semantic limit is imposed on eligible recommendations module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `SeverityUnassessed`, `RemediationUnverified`, `ReviewerIneligible`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `FindingId`, `SeverityEdition`, `Revision`, `ManagementActionRef`, `RetestRef`, `IndependentReviewer`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [L](../../AUDIT-ACCEPTANCE-150.md#l) with isolated synthetic evidence.

Import the eight Recommendation roles at one criteria edition with fake ports. After failed independent remediation retest, a recommended action and its accepted wording remain distinct from verified effectiveness and closure; no Remediation child is exported.

Record the frozen Book scope, criteria edition, original owner evidence and observed result. Audit makes no source-owner writes, payments or postings.

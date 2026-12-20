<!-- Src Findings Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `finding_priority.rs`, `impact_assessment.rs`, `recurrence_assessment.rs`, `severity_methodology.rs`, `urgency_assessment.rs`. The pinned owner design declares `src/findings/classification/mod.rs` at line 2505.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Severity requires criteria and observed impact; proposed, claimed implemented and independently verified remedies are different. An open or recurring issue must not disappear from aggregate counts. Expose only the mapped child interfaces from this root: `finding_priority.rs`, `impact_assessment.rs`, `recurrence_assessment.rs`, `severity_methodology.rs`, `urgency_assessment.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `finding_priority.rs`, `impact_assessment.rs`, `recurrence_assessment.rs`, `severity_methodology.rs`, `urgency_assessment.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified procedure exceptions and assigned management responses
   ↓
Src Findings Classification module boundary
   ↓
independent remediation review
~~~

# Scalability

No semantic limit is imposed on eligible findings / classification module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `SeverityUnassessed`, `RemediationUnverified`, `ReviewerIneligible`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `FindingId`, `SeverityEdition`, `Revision`, `ManagementActionRef`, `RetestRef`, `IndependentReviewer`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Management marks a correction complete. A subsequent independent control retest still fails, so the finding remains open; informational severity remains counted. In a synthetic composition fixture, import each previously qualified child (`finding_priority.rs`, `impact_assessment.rs`, `recurrence_assessment.rs`, `severity_methodology.rs`, `urgency_assessment.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

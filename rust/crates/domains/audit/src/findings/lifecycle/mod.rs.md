<!-- Src Findings Lifecycle interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `closure.rs`, `communication.rs`, `draft.rs`, `management_response.rs`, `remediation.rs`, `reopening.rs`, `review.rs`, `validation.rs`, `verification.rs`. The pinned owner design declares `src/findings/lifecycle/mod.rs` at line 2493.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Severity requires criteria and observed impact; proposed, claimed implemented and independently verified remedies are different. An open or recurring issue must not disappear from aggregate counts. Expose only the mapped child interfaces from this root: `closure.rs`, `communication.rs`, `draft.rs`, `management_response.rs`, `remediation.rs`, `reopening.rs`, `review.rs`, `validation.rs`, `verification.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `closure.rs`, `communication.rs`, `draft.rs`, `management_response.rs`, `remediation.rs`, `reopening.rs`, `review.rs`, `validation.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified procedure exceptions and assigned management responses
   ↓
Src Findings Lifecycle interface composition
   ↓
independent remediation review
~~~

# Scalability

No semantic limit is imposed on eligible findings / lifecycle module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `SeverityUnassessed`, `RemediationUnverified`, `ReviewerIneligible`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `FindingId`, `SeverityEdition`, `Revision`, `ManagementActionRef`, `RetestRef`, `IndependentReviewer`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Management marks a correction complete. A subsequent independent control retest still fails, so the finding remains open; informational severity remains counted. For this module, compare closure over `closure.rs`, `communication.rs`, `draft.rs`, `management_response.rs`, `remediation.rs`, `reopening.rs`, `review.rs`, `validation.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

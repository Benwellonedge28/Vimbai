<!-- Projects safety verification reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/commissioning/safety_verification_reference.rs` responsibility in the Projects design. Consume approved safety owner verification and disallow release on expired/missing scope; no new physical safety procedures herein. Design-only at the pinned repository revision.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership; no external dispatch, physical control, or financial effect.

# Invariants

Consume approved safety owner verification and disallow release on expired/missing scope; no new physical safety procedures herein. Require exact Project/Book scope and applicable `ConfigurationRevision, CriterionId, InspectionRef, DefectRef, DecisionCut`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

# Integration

~~~text
Commissioning and quality owner decisions
   ↓
Projects safety verification reference contract
   ↓
Ready, Restricted, Blocked or NotEvaluated
~~~

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `MissingTest, UnverifiedReview or OpenDefect`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `ConfigurationRevision, CriterionId, InspectionRef, DefectRef, DecisionCut` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

**Proposed; NotRun.** **Acceptance / NotRun.** All tests passed for configuration 4 but a changed configuration 5 lacks review. No project commissioning acceptance, even if installer says complete. A required case without an executed fixture is NotRun. Verify the safety verification reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.

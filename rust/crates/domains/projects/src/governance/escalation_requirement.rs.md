<!-- Projects escalation requirement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/governance/escalation_requirement.rs` responsibility in the Projects design. Separate escalation-needed flag, audience approval and actual notification evidence. Escalation does not grant authority. Design-only at the pinned repository revision.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership; no external dispatch, physical control, or financial effect.

# Invariants

Separate escalation-needed flag, audience approval and actual notification evidence. Escalation does not grant authority. Require exact Project/Book scope and applicable `ProjectScope, DecisionId, ActionId, ProposalRevision, AuthorityRef`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

# Integration

~~~text
Projects proposal and owner-issued authority decision
   ↓
Projects escalation requirement contract
   ↓
Accepted decision or blocked stage transition
~~~

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `StaleApproval, WrongScope or AuthorityPending`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `ProjectScope, DecisionId, ActionId, ProposalRevision, AuthorityRef` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

**Proposed; NotRun.** **Governance / NotRun.** Consulted participant acknowledges a stage gate for rev 2. No transition follows. A proper approval for rev 2 cannot activate rev 3 with altered scope. Verify the escalation requirement result tracks its own scoped evidence; an unavailable owner result stays unresolved.

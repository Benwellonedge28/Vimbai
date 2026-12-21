<!-- Projects handover requirement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/handover/handover_requirement.rs` responsibility in the Projects design. Define accepted deliverables, controls and proof with exact version and clear unresolved criteria. Design-only at the pinned repository revision.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Define accepted deliverables, controls and proof with exact version and clear unresolved criteria. Require exact Project/Book scope and applicable `HandoverId, ItemRevision, ReceiverRef, CustodyRef, ExceptionsCut`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

# Integration

~~~text
Released deliverables and accepting party evidence
   ↓
Projects handover requirement contract
   ↓
Verified transfer status or closure blocker
~~~

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `UnconfirmedReceiver, UnacceptedTransfer or OutstandingRequirement`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `HandoverId, ItemRevision, ReceiverRef, CustodyRef, ExceptionsCut` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

**Proposed; NotRun.** **Handover / NotRun.** Three deliverables dispatched, two accepted and one conditional with open defect. Do not mark unconditional closure. Responsibility transfer requires proof of acceptance; not evidence of Asset title, revenue or settlement. Verify the handover requirement result tracks its own scoped evidence; an unavailable owner result stays unresolved.

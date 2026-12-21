<!-- Projects performance requirement reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/contracts/performance_requirement_reference.rs` responsibility in the Projects design. Link accepted contract criterion, assurance evidence and revision. Keep proposed project performance measurement separate. Design-only at the pinned repository revision.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Link accepted contract criterion, assurance evidence and revision. Keep proposed project performance measurement separate. Require exact Project/Book scope and applicable `SourceRef, ItemId, ScopeKey, Revision, AcceptedQuantity`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

# Integration

~~~text
Approved contract/order references and receiving evidence
   ↓
Projects performance requirement reference contract
   ↓
Contract or procurement project view
~~~

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `StaleSource, PendingAcceptance or LineMismatch`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `SourceRef, ItemId, ScopeKey, Revision, AcceptedQuantity` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

**Proposed; NotRun.** **Contracts / NotRun.** A supplier dispatches 10 items, delivery reports 9 and inspection accepts 7. Keep all three counts. Do not show 10 or 9 eligible accepted items, or create a payable from dispatch. Verify the performance requirement reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.

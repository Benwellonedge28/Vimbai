<!-- Projects resource substitution contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/resources/resource_substitution.rs` responsibility in the Projects design. Require approved compatible type/skill/permitted units under exact work revision; never replace accepted resource usage retroactively. Design-only at the pinned repository revision.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership; no external dispatch, physical control, or financial effect.

# Invariants

Require approved compatible type/skill/permitted units under exact work revision; never replace accepted resource usage retroactively. Require exact Project/Book scope and applicable `ProjectScope, ResourceRef, SlotRange, Quantity, Cut`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

# Integration

~~~text
Qualified availability and approved work need
   ↓
Projects resource substitution contract
   ↓
Proposed or verified resource coverage
~~~

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `IncompatibleUnit, CapacityConflict or UnknownCut`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `ProjectScope, ResourceRef, SlotRange, Quantity, Cut` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

**Proposed; NotRun.** **Capacity / NotRun.** Two simultaneous requests for 6 hours against 8 hours cannot both be confirmed under the same availability cut. Unknown availability is not time free to book. Verify the resource substitution result tracks its own scoped evidence; an unavailable owner result stays unresolved.

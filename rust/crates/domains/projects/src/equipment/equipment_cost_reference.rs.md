<!-- Projects equipment cost reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/equipment/equipment_cost_reference.rs` responsibility in the Projects design. Link qualified Costing measure and actual provider references; machine hours not multiplied into ledger amounts in Projects. Design-only at the pinned repository revision.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Link qualified Costing measure and actual provider references; machine hours not multiplied into ledger amounts in Projects. Require exact Project/Book scope and applicable `ItemId, LotOrAssetId, ScopeKey, Quantity, OwnerRevision`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

# Integration

~~~text
Equipment/Inventory owner state and project usage
   ↓
Projects equipment cost reference
   ↓
Scoped asset/material assignment or evidence view
~~~

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `UnavailableAsset, UnverifiedReturn or WrongUnit`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `ItemId, LotOrAssetId, ScopeKey, Quantity, OwnerRevision` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

**Proposed; NotRun.** **Equipment / NotRun.** A work order is marked complete but no verified return-to-service decision exists. Keep equipment unavailable for release; planned consumption cannot reduce inventory and an unaccepted return cannot replenish it. Separately verify this equipment cost reference read model reports unavailable rather than making an unqualified owner result appear complete.

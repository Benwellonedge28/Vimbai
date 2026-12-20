<!-- Shortage Detection; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/materials/shortage_detection.rs` responsibility in the pinned owning design. Compare comparable accepted supply and required quantity at cutoff, exposing unknown shipment/acceptance separately. The planned target `src/materials/shortage_detection.rs` is declared in its pinned owner design, line 1297.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Compare comparable accepted supply and required quantity at cutoff, exposing unknown shipment/acceptance separately. Require exact Project/Book scope and applicable `ItemId, LotOrAssetId, ScopeKey, Quantity, OwnerRevision`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

# Integration

~~~text
Equipment/Inventory owner state and project usage
   ↓
Shortage Detection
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

**Proposed; NotRun.** Original suite case: A work order is marked complete but no verified return-to-service decision exists. Keep equipment unavailable for release; planned consumption cannot reduce inventory and an unaccepted return cannot replenish it. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Compare comparable accepted supply and required quantity at cutoff, exposing unknown shipment/acceptance separately.

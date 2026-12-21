# Ownership

This file owns the planned `src/equipment/equipment_reservation.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Reserve only qualified capacity and record original idempotency key; never assume owner grant from snapshot.

Design-only at the pinned repository revision.

Exact repository placement verified against pinned master line 1266; planned design only, not implementation evidence.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Reserve only qualified capacity and record original idempotency key; never assume owner grant from snapshot. Require exact Project/Book scope and applicable `ItemId, LotOrAssetId, ScopeKey, Quantity, OwnerRevision`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

Reconciliation rule: Maintain original reservation key and accept capacity only from a qualified owner receipt.

# Integration

```text
Equipment/Inventory owner state and project usage
   ↓
Projects equipment/equipment_reservation
   ↓
Scoped asset/material assignment or evidence view
```

Use owner-provided authority and source refs. When effects cross domains, validate handoff with original IDs and preserve explicit unknown dispositions.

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

File-specific proposed acceptance (NotRun): Two project requests reference a single reserved office printer; after missing reply use original ID rather than assume another reservation.

Run [PRJ113-04](../../PROJECTS-CONTROLS-ACCEPTANCE-113.md#prj113-04) plus focused positive and refusal tests for the module rule: Reserve only qualified capacity and record original idempotency key; never assume owner grant from snapshot. Assert final accepted evidence and no unauthorized externally owned state changes. New behavior remains NotRun.

# Ownership

This file owns the Manufacturing Rev132 acceptance fixtures, case qualifications and implementation gates.

# Does not own

This file does not own safety authority, operational control, deployment approval, legal interpretation or posting.

# Invariants

Manufacturing is design-only at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. A receipt must be scoped by emitter, operation, kind, payload revision and processing outcome. No optimistic display status constitutes proof.

# Integration

```text
synthetic commercial operator, network and demand fixtures
   ↓
Manufacturing planning and execution acceptance suite
   ↓
Manufacturing implementers and owner-port test harness
```

# Scalability

No semantic limit is imposed on valid service or trip history. Exercise multi-page cases with scoped cursor, TTL/expiry and a fixed authorized snapshot.

# Determinism

Pin effective editions, clock, civil timezone and accepted source order; replay duplicates and deliberately reversed client delivery.

# Resource safety

Use safe Rust; inject faults in isolated tests and narrowly scope credentials. Do not use real vehicles, infrastructure or operating credentials.

# Errors

Test authorization, incompatible editions, competing writes and unknown outcomes separately. Read pending original operation before retry.

# Serialization

Keep machine-readable state, source ID, units and effective time in fixtures; check exact replay and retained prior payload compatibility.

# Testing

## Handoff qualification

M132-C: ten ordered, eight completion-qualified, seven release-qualified, one held, two outstanding; no implied Inventory receipt.

Pinned owner: `rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All nine acceptance fixtures are **NotRun**. Pinned Assets, Workflow, Budgeting and Costing test results qualify only their own implementations. Pinned Costing persists a job cost entry before updating the job aggregate. A qualified purchase or cost entry receipt cannot prove that the aggregate was refreshed, a payable was independently recognized or a journal posted.

### M132-A

**Scope and current approval.** Plan an ordinary civilian household goods job under explicitly granted Book and site. After approval for V1 change scope to V2 and attempt release using V1; deny without starting work, stock effects or reviving revoked rights. Exercise Personal, Household, Community, Hustle, Sole Trader and Company through same explicit authorities.

### M132-B

**Capacity and schedule.** Two ordinary work requests compete for one approved resource in [08:00,09:00). Only one qualifies for committed reservation; adjacent [09:00,10:00) need not conflict. Stale/unavailable authority leaves candidate unresolved; publishing a schedule does not control equipment.

### M132-C

**Partial work order completion.** Order ten ordinary units and qualify completion evidence for eight. Of those, seven qualify for release and one on hold. Keep two outstanding; no Inventory receipt status unless independently issued.

### M132-D

**Restart after evidence commit.** Capture a reviewed administrative work event, commit, then drop reply. Recover original ID, stable receipt and exact version; same ID changed quantity conflicts. Do not execute work, append duplicate events or recreate downstream stock/cost effects.

### M132-E

**Inventory stages.** With 12 approved ordinary input units, 10 independently issued and eight qualified consumed, show issued ten and consumed eight, not twelve. Retain two issued unused until a qualified disposition arrives. For seven qualified outputs with five independently received into stock, report five in stock, two pending.

### M132-F

**BOM and lineage.** A normal civilian product planning BOM V1 refers to authorized component A; V2 substitutes qualified B. Existing work pinned to V1 retains A and scanned lot evidence, no inferred B. Any missing/cyclic component or Book mismatch blocks the new plan mapping.

### M132-G

**Administrative rework does not release.** Two held ordinary units have accepted administrative rework evidence. Without separately qualified quality disposition and competent release they stay held, and no physical procedure or automatic stock status is generated.

### M132-H

**Subcontractor chain.** Send eight units for a qualified civilian work order; contractor confirms six, two unmatched. Receive verified output evidence for four and accept three; carry unresolved differences and independent invoice/cost/settlement references without assumption of payment.

### M132-I

**Operational WIP versus cost and posting.** Given eight ordinary units recorded complete, five qualified output receipts and one independently persisted job-cost line, show all three dimensions. An unrefreshed job total or missing Ledger receipt stays unresolved; valuation/posting belong to other owners.

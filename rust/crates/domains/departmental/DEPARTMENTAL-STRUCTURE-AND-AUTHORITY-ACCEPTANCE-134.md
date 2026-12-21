# Ownership

This file owns the Departmental Rev134 acceptance fixtures, case qualifications and implementation gates.

# Does not own

This file does not own safety authority, operational control, deployment approval, legal interpretation or posting.

# Invariants

Departmental is design-only at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. A receipt must be scoped by emitter, operation, kind, payload revision and processing outcome. No optimistic display status constitutes proof.

# Integration

```text
synthetic commercial operator, network and demand fixtures
   ↓
Departmental structure and responsibility acceptance suite
   ↓
Departmental implementers and owner-port test harness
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

Rename preserves dated alias and canonical identity; similar names in another entity do not merge; disallow structural cycles without changing authorized functional reporting.

Pinned owner: `rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All eight acceptance fixtures are **NotRun**. Pinned Assets, Workflow, Budgeting and Costing test results qualify only their own implementations. Pinned Accounting departments.rs documents equal-share headcount allocation without reading headcount, and interdepartmental-bill approval returns an implied journal rather than posting it. Preserve these legacy behaviors; do not present their results as qualified factual headcount allocations or posting receipts.

### D134-A

**Preserve department ID and recheck scope.** Rename a department with active historical reports. Resolve original old-name alias at recorded interval while keeping one canonical ID. A second department with same code in another legal entity remains separate; among six Book contexts profile alone cannot read, mutate or grant membership.

### D134-B

**Matrix reporting versus hierarchy.** Functional oversight links two departments while their operational containment stays acyclic. Reject proposed structural cycle, allow a separately qualified cross-functional relation without new grants, and keep previous reporting snapshot after reparenting.

### D134-C

**Restructure with outstanding obligations.** Before merging two departments, preserve historical IDs, prior postings and dated aliases. Move no unresolved responsibility automatically; activate approved successor routing only after precise mapping is verified. Changing proposal after approval or replaying after lost reply cannot redo the cutover.

### D134-D

**Delegation tied to action and revision.** Grant temporary approval for a defined amount/scope under approved policy, not reserved authority. Revoke or expire before write and replay prior approval; fail closed. Functional reporting and management appointment confer no implicit Security or payroll grant.

### D134-E

**Historical accounting dimensions.** Map one qualified department to different authorised accounting dimensions before/after a date. Old transactions retain their posted dimension. Current structure or renamed manager can't reclassify past journals; unknown dimension mapping blocks new requests explicitly.

### D134-F

**Cost-pool basis and allocation.** A qualified USD 90 input uses verified headcount 2 and 1 as a driver. Only accept an independent Costing output matching approved USD 60 and USD 30 basis; legacy equal shares or exclusion/omission cannot qualify solely because total is USD 90. No new journal from an allocation view.

### D134-G

**Committed budget versus actuals.** Approved USD 100 baseline and confirmed USD 30 reservation leave qualified USD 70 availability if Budgeting says so; no posted spend yet. A concurrent attempt on last funds loses under owner guard. Change amount or scope invalidates approval; qualified release does not equal spent.

### D134-H

**Responsibility-centre evidence.** A department assigned to service and profit centres has approved service for seven units and qualified recognized revenue USD 50 but no posted receipt. Show separate views without doubling revenue, no settlement or recognition inferred from internal billing approval.

# Ownership

This file owns the planned `src/work_breakdown/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Compose stable work-breakdown identity, hierarchy, mapping and roll-up without taking ownership of chart accounts or external obligations.

Design-only at the pinned repository revision.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 928; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Compose stable work-breakdown identity, hierarchy, mapping and roll-up without taking ownership of chart accounts or external obligations. Accept the applicable `WbsId, NodeId, ParentId, WbsRevision, DeliverableRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

Reconciliation rule: Hierarchy roll-up identifies nodes by stable IDs and preserves parent references across labels; unrelated work items sharing a title remain separate. Explicit child contracts: `control_account_reference.rs`, `cost_object_reference.rs`, `decomposition.rs`, `deliverable_binding.rs`, `dictionary.rs`, `hierarchy.rs`, `hierarchy_validation.rs`, `numbering.rs`, `planning_package.rs`, `progress_rollup.rs`, `responsibility_reference.rs`, `revision.rs`, `work_breakdown_node.rs`, `work_breakdown_structure.rs`, `work_package.rs`.

# Integration

```text
Planned scope and accepted deliverable mapping
   ↓
Projects work_breakdown/mod
   ↓
Accepted work hierarchy or scoped rollup
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `DuplicateParent, Cycle or MixedRevision` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `WbsId, NodeId, ParentId, WbsRevision, DeliverableRef` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

File-specific acceptance (NotRun): Given root R with N1 and N2 both named Review, show two children and count both once under R.

Use [PRJ112-05](../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-05) and focused positive/negative tests of the specific file rule: Compose stable work-breakdown identity, hierarchy, mapping and roll-up without taking ownership of chart accounts or external obligations. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.

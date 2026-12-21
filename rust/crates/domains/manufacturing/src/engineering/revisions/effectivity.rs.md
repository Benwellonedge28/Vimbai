<!-- Apply new edition only at eligible cut; planned design only, no implementation claimed. -->

# Ownership

This file owns apply new edition only at eligible cut for EffectivePeriod, PlanRevision and WorkOrderCut.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

A later eligible revision does not change earlier orders

# Integration

~~~text
Scoped EffectivePeriod, PlanRevision and WorkOrderCut
   ↓
Apply new edition only at eligible cut
   ↓
Authorized effectivity view
~~~

# Scalability

Index by scoped effectivity key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for effectivity.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, EffectivePeriod, PlanRevision and WorkOrderCut, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** New V2 order can cite B; old V1 stays A.

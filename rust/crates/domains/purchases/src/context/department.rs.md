<!-- Represent department attribution in purchase context; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent department attribution in purchase context.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Department change cannot broaden approval

# Integration

~~~text
Governed department refs
   ↓
Represent department attribution in purchase context
   ↓
Purchase review
~~~

# Scalability

Use the scoped department key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for department and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound department evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale department remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct department qualification tags

# Testing

**Proposed; NotRun.** New department changes guarded inputs where policy applies

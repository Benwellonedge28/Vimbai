<!-- Carry recorded jurisdiction metadata and source revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry recorded jurisdiction metadata and source revision.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Metadata does not issue exemption or change authorizations

# Integration

~~~text
Qualified scope metadata
   ↓
Carry recorded jurisdiction metadata and source revision
   ↓
Policy lookup
~~~

# Scalability

Use the scoped jurisdiction context key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for jurisdiction context and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound jurisdiction context evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale jurisdiction context remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct jurisdiction context qualification tags

# Testing

**Proposed; NotRun.** Changed jurisdiction field requires recheck, not old approval

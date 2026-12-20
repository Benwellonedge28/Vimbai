<!-- Bind procurement facts to one Book; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind procurement facts to one Book.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Same labels in another Book never replace qualified IDs

# Integration

~~~text
Book scope authority
   ↓
Bind procurement facts to one Book
   ↓
Procurement indexing
~~~

# Scalability

Use the scoped book context key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for book context and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound book context evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale book context remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct book context qualification tags

# Testing

**Proposed; NotRun.** Swap supplier from another Book and fail despite equal totals

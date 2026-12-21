<!-- Scope exact facility to delivery evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Scope exact facility to delivery evidence.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Warehouse label alone cannot certify inspection

# Integration

~~~text
Qualified facility relation and receipts
   ↓
Scope exact facility to delivery evidence
   ↓
Receipt qualification
~~~

# Scalability

Use the scoped facility key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for facility and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound facility evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale facility remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct facility qualification tags

# Testing

**Proposed; NotRun.** Same facility label in foreign Book not accepted

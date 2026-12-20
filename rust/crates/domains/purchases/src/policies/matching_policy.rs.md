<!-- Resolve qualified matching prerequisites; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve qualified matching prerequisites.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Amount agreement cannot bypass supplier/Book/unit mismatch

# Integration

~~~text
Qualified accepted evidence and exact policy version
   ↓
Resolve qualified matching prerequisites
   ↓
Variance review
~~~

# Scalability

Use the scoped matching policy key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for matching policy and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound matching policy evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale matching policy remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct matching policy qualification tags

# Testing

**Proposed; NotRun.** USD25 and supportedUSD22.50 with varianceUSD2.50 only

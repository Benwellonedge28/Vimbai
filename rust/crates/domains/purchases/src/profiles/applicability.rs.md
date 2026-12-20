<!-- Evaluate allowed profile usage independently from act authorization; planned design only, no implementation claimed. -->

# Ownership

This file owns Evaluate allowed profile usage independently from act authorization.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Already approved supplier in other Book remains unapproved

# Integration

~~~text
Book capabilities and profile mapping evidence
   ↓
Evaluate allowed profile usage independently from act authorization
   ↓
Purchase preflight
~~~

# Scalability

Use the scoped applicability key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for applicability and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound applicability evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale applicability remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct applicability qualification tags

# Testing

**Proposed; NotRun.** Distinct Company Book needs own approval

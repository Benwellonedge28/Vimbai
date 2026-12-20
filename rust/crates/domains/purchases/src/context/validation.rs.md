<!-- Compare Book scope before local invoice labels; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare Book scope before local invoice labels.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Matching invoice number does not override authority scope

# Integration

~~~text
Purchase scope and qualified supplier issuer
   ↓
Compare Book scope before local invoice labels
   ↓
Ingestion preflight
~~~

# Scalability

Use the scoped validation key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for validation and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound validation evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale validation remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct validation qualification tags

# Testing

**Proposed; NotRun.** Wrong Book rejected before label match

<!-- Select governing exact policy at named cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Select governing exact policy at named cut.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Ambiguous eligibility not permissive

# Integration

~~~text
Scope, resolved profile and published editions
   ↓
Select governing exact policy at named cut
   ↓
Purchase admission
~~~

# Scalability

Use the scoped policy resolution key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for policy resolution and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound policy resolution evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale policy resolution remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct policy resolution qualification tags

# Testing

**Proposed; NotRun.** Changing approved scope triggers re-evaluation

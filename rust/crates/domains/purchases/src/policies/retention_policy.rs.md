<!-- Retain return and original acquisition evidence by cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain return and original acquisition evidence by cut.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Removal from current UI cannot erase linked approved financial references

# Integration

~~~text
Published retention rules and owner records
   ↓
Retain return and original acquisition evidence by cut
   ↓
Archive reads
~~~

# Scalability

Use the scoped retention policy key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for retention policy and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound retention policy evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale retention policy remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct retention policy qualification tags

# Testing

**Proposed; NotRun.** Old return and credit remain retained at named cut

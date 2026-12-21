<!-- Resolve purchasing participant as scoped reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve purchasing participant as scoped reference.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Buyer label cannot bind another Book's vendor or document

# Integration

~~~text
Identity and purchase scope
   ↓
Resolve purchasing participant as scoped reference
   ↓
Intake guard
~~~

# Scalability

Use the scoped buyer key for indexed access or stable pagination under one cut

# Determinism

Pin source evidence revisions for buyer and replay original operation without a second effect

# Resource safety

Enforce permission before lookup and bound buyer evidence to configured allocations without unsafe Rust

# Errors

Unqualified, wrong-scope or stale buyer remains explicitly unresolved or rejected

# Serialization

Typed scope, source and effective version with distinct buyer qualification tags

# Testing

**Proposed; NotRun.** Wrong scoped buyer blocks same-number document auto-binding

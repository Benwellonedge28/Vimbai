<!-- Check demand input and explicit scope without promotion; planned design only, no implementation claimed. -->

# Ownership

This file owns Check demand input and explicit scope without promotion.

# Does not own

This file does not own Producer owner decisions, payment execution, order dispatch, inventory mutations or Ledger effects.

# Invariants

Validated need is still not authorization to issue

# Integration

~~~text
Typed demand form and governing context
   ↓
Check demand input and explicit scope without promotion
   ↓
Intake guard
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

**Proposed; NotRun.** Valid twelve-unit need remains eligible draft

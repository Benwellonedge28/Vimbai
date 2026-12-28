> **Do not create this Rust file.** `open` in `registry.rs` does this. Reason and full list: [the folder page](../mod.rs.md). The rest of this page is kept as
> design history.

<!-- Draft payroll as independent scope; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve draft administrative workflow admission only.

# Does not own

This file does not own payment execution or posting.

# Invariants

HR appointment doesn't automatically generate a payroll draft, and approved draft isn't durable finance outcome.

# Integration

~~~text
Explicit authorized payroll draft intent and optional related employment ref
   ↓
Draft payroll as independent scope
   ↓
Payroll review queue
~~~

# Scalability

Page provisional runs within Book scope.

# Determinism

Pin intent digest and policy edition.

# Resource safety

No autopromotion from external event.

# Errors

DraftAuthorityMissing.

# Serialization

Retain draft lifecycle state and independent employment proof link.

# Testing

**Proposed; NotRun.** Appointment-only request no new draft without payroll authority.

<!-- Mandatory completion constraints; planned design only, no implementation claimed. -->

# Ownership

This file owns require owner proof for each mandatory checklist item.

# Does not own

This file does not own inferring progress percentage as evidence.

# Invariants

A 100% display cannot remove unresolved requirements or promote acceptance.

# Integration

~~~text
Activity constraint edition and checklist readback
   ↓
Mandatory completion constraints
   ↓
Acceptance guard
~~~

# Scalability

Check every required item in scoped pages.

# Determinism

Pin constraints to original activity cut.

# Resource safety

Missing data isn't true or false completion.

# Errors

ConstraintUnverified.

# Serialization

Serialize applicability and qualifying evidence refs.

# Testing

**Proposed; NotRun.** Missing mandatory item keeps acceptance pending.

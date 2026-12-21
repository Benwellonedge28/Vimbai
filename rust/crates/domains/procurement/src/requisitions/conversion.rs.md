<!-- Recover conversion result; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind proposed conversion to original operation and approved requirement revision.

# Does not own

This file does not own Award, order, stock or payable inference.

# Invariants

Lost reply must resolve same operation, never duplicate conversion

# Integration

~~~text
Requisition decision and owner outcome store
   ↓
Recover conversion result
   ↓
Order proposal
~~~

# Scalability

Lookup original outcome without scanning requisitions

# Determinism

Immutable semantic digest includes supplier

# Resource safety

Keep outcome read within scope

# Errors

Changed supplier conflicts even if totals equal

# Serialization

Operation ID, commit revision, scope

# Testing

**Proposed; NotRun.** Lost reply and same total swapped supplier cannot create second result

<!-- Catalogue contract: attribute constraint; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify permitted attribute values.

# Does not own

This file does not own Regulatory certification.

# Invariants

No sourced reference traversals outside authorized schema

# Integration

~~~text
Scoped schema edition and product value
   ↓
Catalogue contract: attribute constraint
   ↓
Configuration validator
~~~

# Scalability

Bound validation work by input cost

# Determinism

Sort typed constraint results consistently

# Resource safety

Terminate cycles gracefully

# Errors

Recursive or unsupported combination invalid

# Serialization

Constraint ID, edition and normalized clause

# Testing

**Proposed; NotRun.** Reject cyclic component qualification without activation

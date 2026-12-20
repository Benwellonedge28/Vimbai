<!-- Read maintenance eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns Document record visibility separately from execution capability.

# Does not own

This file does not own Role management or physical permission.

# Invariants

Unbound Book profile and action denied are distinct

# Integration

~~~text
Books profile binding and Access Control proof
   ↓
Read maintenance eligibility
   ↓
Maintenance admission
~~~

# Scalability

Resolve only named object and action

# Determinism

Deterministic eligibility order

# Resource safety

Permit authorized reads without capability promotion

# Errors

Unresolved profile distinct from denied

# Serialization

Profile edition, object and decision status

# Testing

**Proposed; NotRun.** Hustle missing binding still reads only with independent grant

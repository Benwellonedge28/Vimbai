<!-- Facility scope binding; planned design only, no implementation claimed. -->

# Ownership

This file owns facility link and scoped administrative cut.

# Does not own

This file does not own facility operation or physical settings.

# Invariants

Site mismatch blocks release independently of role.

# Integration

~~~text
Facility registry
   ↓
Facility scope binding
   ↓
Work release reviewer
~~~

# Scalability

Lookup indexed Book-site pairs.

# Determinism

Carry exact facility revision.

# Resource safety

Do not infer from device location.

# Errors

WrongFacility, MissingFacility.

# Serialization

Store facility ID and scope.

# Testing

**Proposed; NotRun.** A valid approver at a different facility cannot release V1.

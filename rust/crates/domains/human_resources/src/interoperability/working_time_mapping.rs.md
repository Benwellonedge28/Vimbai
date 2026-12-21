<!-- Stable assignment ID mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns normalize qualified time carrier without losing source scope.

# Does not own

This file does not own creating approval or payline.

# Invariants

A1→A2 without qualified crosswalk is mismatch although totals equal.

# Integration

~~~text
Authoritative worker assignment and mapping edition
   ↓
Stable assignment ID mapping
   ↓
Payroll import validator
~~~

# Scalability

Verify rows in exact source/target key order.

# Determinism

Pin original unit/cut and mapping revision.

# Resource safety

No default mapping based on name/location.

# Errors

AssignmentMappingUnknown.

# Serialization

Preserve original and mapped IDs plus safe outcome.

# Testing

**Proposed; NotRun.** Equal total at incompatible assignment fails mapping.

<!-- Exact attendance source crosswalk; planned design only, no implementation claimed. -->

# Ownership

This file owns map original assignment and approved time evidence without changing scope.

# Does not own

This file does not own admitting payable hours.

# Invariants

Equal aggregate cannot map A1 proof onto A2.

# Integration

~~~text
HR source refs and approved exact crosswalk
   ↓
Exact attendance source crosswalk
   ↓
Attendance intake adapter
~~~

# Scalability

Page immutable mapping rows by scoped ID.

# Determinism

Freeze source identity, edition and period.

# Resource safety

Unresolved scope blocks remapping.

# Errors

AssignmentMappingMismatch.

# Serialization

Store original and destination refs with explicit qualification.

# Testing

**Proposed; NotRun.** Substitute A2 at same hours, reject.

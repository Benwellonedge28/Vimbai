<!-- Stable identity on reactivation; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify restore of exact scoped existing department.

# Does not own

This file does not own registering new unrelated same-name unit.

# Invariants

Historical rename does not produce new department; another entity with same code separate.

# Integration

~~~text
Current authority, inactive original ID and history
   ↓
Stable identity on reactivation
   ↓
Lifecycle admission
~~~

# Scalability

Resolve original stable ID before any proposal.

# Determinism

Pin exact prior revision and alias ranges.

# Resource safety

Don't use name as restore key.

# Errors

IdentityAmbiguous, ScopeMismatch.

# Serialization

Store original ID and new lifecycle transition independently.

# Testing

**Proposed; NotRun.** Rename then reactivation keeps one canonical ID for scope.

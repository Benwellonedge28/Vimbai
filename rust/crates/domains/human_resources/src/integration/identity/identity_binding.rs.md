<!-- Scoped person-to-worker binding; planned design only, no implementation claimed. -->

# Ownership

This file owns bind independently qualified person and worker references.

# Does not own

This file does not own issuing credentials or granting Book access.

# Invariants

Equal display names in two Books never share WorkerId or qualified links automatically.

# Integration

~~~text
Identity owner reference and Book-scoped worker record
   ↓
Scoped person-to-worker binding
   ↓
HR scoped lookup
~~~

# Scalability

Index stable bindings with controlled reads.

# Determinism

Freeze binding revision and applied source ID.

# Resource safety

Do not reveal alternate Book existence.

# Errors

IdentityScopeMismatch, BindingUnknown.

# Serialization

Serialize private owner ref and scoped HR ID separately.

# Testing

**Proposed; NotRun.** Matching names with different Book scopes do not merge.

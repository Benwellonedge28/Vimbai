<!-- Paid grant Book scope; planned design only, no implementation claimed. -->

# Ownership

This file owns checking that paid service grant evidence targets the exact eligible Book.

# Does not own

This file does not own authorizing support viewers or moving paid service between Books.

# Invariants

Provider-confirmed payment for A can qualify only a matching A grant. A diagnostic read grants no state changes.

# Integration

~~~text
Scoped grant candidate and payment evidence
   ↓
Paid grant Book scope
   ↓
Entitlement evaluation
~~~

# Scalability

Lookup by exact scope first.

# Determinism

Pin grant, target and offer revisions.

# Resource safety

Return no payment data to views disallowed by current scope.

# Errors

ScopeMismatch, MissingProof and ReadOnlyScope differ.

# Serialization

Persist Book and tier binding and provider evidence ref without credentials.

# Testing

**Proposed; NotRun.** Book A payment cannot unlock Book B; support diagnostics are read-only.

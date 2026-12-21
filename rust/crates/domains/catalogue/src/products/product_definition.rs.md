<!-- Catalogue contract: product definition; planned design only, no implementation claimed. -->

# Ownership

This file owns Maintain stable product definition.

# Does not own

This file does not own Historical sales terms.

# Invariants

Changing display NAME never replaces stable product key

# Integration

~~~text
Scoped definition edit proof
   ↓
Catalogue contract: product definition
   ↓
Catalogue details
~~~

# Scalability

Index one stable key across versions

# Determinism

Reproducible historical cut

# Resource safety

Reject foreign-key association early

# Errors

Scope mismatch not fallback alias

# Serialization

Product key, edition and display fields

# Testing

**Proposed; NotRun.** Alias duplicates in two catalogues stay independent

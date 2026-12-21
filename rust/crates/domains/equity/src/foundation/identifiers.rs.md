<!-- Scope equity register identifiers; planned design only, no implementation claimed. -->

# Ownership

This file owns stable entity, class and holder identifiers.

# Does not own

This file does not own identity verification or Book membership.

# Invariants

Exact owner tuple is independent of holder name and aggregate unit balance

# Integration

~~~text
Corporate register evidence
   ↓
Scope equity register identifiers
   ↓
Equity registration
~~~

# Scalability

Index issuer, class and holder keys separately

# Determinism

Issuer scope dominates matching order

# Resource safety

Do not expose other issuer names on key conflict

# Errors

IssuerScopeMismatch without lookup details

# Serialization

Versioned EntityId, ClassId, HolderId and BookId

# Testing

**Proposed; NotRun.** Equal aggregate units with different holder IDs fail migration.

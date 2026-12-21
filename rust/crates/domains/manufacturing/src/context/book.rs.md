<!-- Book context binding; planned design only, no implementation claimed. -->

# Ownership

This file owns stable Book scope for a work record.

# Does not own

This file does not own Book lifecycle and membership.

# Invariants

No profile or Book label grants authority.

# Integration

~~~text
Book context authority
   ↓
Book context binding
   ↓
Planning request validation
~~~

# Scalability

Resolve exact ID per request.

# Determinism

Pin Book and authority revision.

# Resource safety

Reject missing or foreign scopes.

# Errors

WrongBook, MissingContext.

# Serialization

Serialize scoped Book ID not display name.

# Testing

**Proposed; NotRun.** A Company label cannot authorize a Household work record.

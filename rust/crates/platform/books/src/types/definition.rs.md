<!-- Profile family definitions; planned design only, no implementation claimed. -->

# Ownership

This file owns profile family definitions for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Declare all six types with stable distinct IDs.

# Integration

~~~text
Scoped profile family definitions evidence
   ↓
Profile family definitions
   ↓
Book view restricted to profile family definitions
~~~

# Scalability

Load only the required keyed profile family definitions rows at the requested cutoff.

# Determinism

Pin scope and version for profile family definitions and retain old Book revisions.

# Resource safety

Do not expose profile family definitions rows from a foreign Book or act on missing evidence.

# Errors

MissingDefinitionEvidence, WrongBook.

# Serialization

Version profile family definitions with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Hustle and Sole Trader stay distinct despite same owner.

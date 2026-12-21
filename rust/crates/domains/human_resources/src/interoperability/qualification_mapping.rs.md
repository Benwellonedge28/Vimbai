<!-- Credential evidence type preserved; planned design only, no implementation claimed. -->

# Ownership

This file owns map course completion vs verified credential reference without role inference.

# Does not own

This file does not own certifying workers or granting roles.

# Invariants

Training completion is not the separately verified unexpired qualification required.

# Integration

~~~text
Source credential and course evidence with exact issuer scope
   ↓
Credential evidence type preserved
   ↓
Roster/HR qualification review
~~~

# Scalability

Map only permitted role-specific evidence types.

# Determinism

Freeze credential issuer and applicable date cut.

# Resource safety

Reject unsupported kind without guessed equivalence.

# Errors

QualificationTypeMismatch.

# Serialization

Keep evidence role and separate exact authority ref.

# Testing

**Proposed; NotRun.** Course record alone maps to training, leaves required credential missing.

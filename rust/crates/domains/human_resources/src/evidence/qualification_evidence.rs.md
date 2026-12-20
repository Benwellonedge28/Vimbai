<!-- Role qualification original source; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify original verified credential type over independent training.

# Does not own

This file does not own issuing professional clearance.

# Invariants

Course completed but independent unexpired credential absent means not qualified.

# Integration

~~~text
Versioned verified credential record and role exact requirement
   ↓
Role qualification original source
   ↓
Role and roster qualification
~~~

# Scalability

Check scoped proof requirements in bounded groups.

# Determinism

Pin validity dates/owner and exact role scope.

# Resource safety

No substitution of internal completion note.

# Errors

CredentialEvidenceMissing.

# Serialization

Keep issuer receipt, validity window and training ref separate.

# Testing

**Proposed; NotRun.** Course complete never confers qualification alone.

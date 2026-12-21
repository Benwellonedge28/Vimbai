<!-- Book-aware worker duplicate evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns classify exact identity duplication only in permitted scope.

# Does not own

This file does not own merging workers or exporting identities.

# Invariants

Same name across Books never a duplicate; proposed crosswalk needs stable identifiers.

# Integration

~~~text
Authorized source identities
   ↓
Book-aware worker duplicate evidence
   ↓
Workforce registration precheck
~~~

# Scalability

Index scoped identifiers not names globally.

# Determinism

Canonical stable ID and scope equality.

# Resource safety

Do not reveal unrelated source counts.

# Errors

IdentityAmbiguous, ScopeMismatch.

# Serialization

Retain safe candidate class and scoped proof.

# Testing

**Proposed; NotRun.** Two identical display names across Books remain separate.

<!-- Scoped department activation proof; planned design only, no implementation claimed. -->

# Ownership

This file owns verify admission against exact stable entity/Book ID.

# Does not own

This file does not own granting access based on profile.

# Invariants

Canonical ID remains independent of alias or same code in another legal entity.

# Integration

~~~text
Qualified department lifecycle and entity scope
   ↓
Scoped department activation proof
   ↓
Department state gate
~~~

# Scalability

Index only authorized Book scope.

# Determinism

Pin exact original identity and active edition.

# Resource safety

Profile switch alone never grants rights.

# Errors

ActivationScopeMismatch.

# Serialization

Store original Book/entity refs and lifecycle receipt.

# Testing

**Proposed; NotRun.** Same code across entities never activates unintended department.

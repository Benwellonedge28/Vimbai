<!-- Charter authorization proof validation; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify original charter approval reference.

# Does not own

This file does not own creating project identity or granting scope.

# Invariants

R3 proof does not qualify changed R4; proof remains tied to R3.

# Integration

~~~text
Scoped owner approval receipt and candidate charter
   ↓
Charter authorization proof validation
   ↓
Registration guard
~~~

# Scalability

Lookup receipts by exact scope.

# Determinism

Verify digest and effective period.

# Resource safety

Minimize private approval data on denial.

# Errors

ProofScopeMismatch.

# Serialization

Persist opaque receipt and exact charter revision.

# Testing

**Proposed; NotRun.** Change charter but retain approval token; block registration.

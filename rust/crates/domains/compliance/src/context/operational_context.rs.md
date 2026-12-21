<!-- Design proof separate from tests in operation; planned design only, no implementation claimed. -->

# Ownership

This file owns design proof separate from tests in operation for OperationWindow and scoped sampled facts.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No operations not operating pass

# Integration

~~~text
Scoped OperationWindow and scoped sampled facts
   ↓
Design proof separate from tests in operation
   ↓
Authorized operational context review
~~~

# Scalability

Page indexed operational context records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior operational context status and immutable history.

# Serialization

Versioned scope, OperationWindow and scoped sampled facts, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Zero sampled still NotRun.

<!-- Show employer obligations and fund confirmations separately; planned design only, no implementation claimed. -->

# Ownership

This file owns show employer obligations and fund confirmations separately for EmployerScope, schedule and fund receipts.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Scheduled amounts not proof of cash

# Integration

~~~text
Scoped EmployerScope, schedule and fund receipts
   ↓
Show employer obligations and fund confirmations separately
   ↓
Authorized contribution schedule review
~~~

# Scalability

Index scoped contribution schedule at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original contribution schedule state unchanged.

# Serialization

Versioned scope, EmployerScope, schedule and fund receipts, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD100 planned and USD80 confirmed yields USD20 unconfirmed.

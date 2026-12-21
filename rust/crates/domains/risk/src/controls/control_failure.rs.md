<!-- Log observed failure evidence, not person attribution; planned design only, no implementation claimed. -->

# Ownership

This file owns log observed failure evidence, not person attribution for ControlRef, failure observation and scope.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No automatic penalty from reviewed indicator

# Integration

~~~text
Scoped ControlRef, failure observation and scope
   ↓
Log observed failure evidence, not person attribution
   ↓
Authorized control failure review
~~~

# Scalability

Index scoped control failure at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original control failure state unchanged.

# Serialization

Versioned scope, ControlRef, failure observation and scope, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Missing owner proof leaves treatment unresolved.

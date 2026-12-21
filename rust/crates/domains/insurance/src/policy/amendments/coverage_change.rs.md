<!-- Version coverage change proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns version coverage change proposal for PolicyEdition, limit basis and approval evidence.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Unknown and zero limits distinguishable

# Integration

~~~text
Scoped PolicyEdition, limit basis and approval evidence
   ↓
Version coverage change proposal
   ↓
Authorized coverage change review
~~~

# Scalability

Index scoped coverage change at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original coverage change state unchanged.

# Serialization

Versioned scope, PolicyEdition, limit basis and approval evidence, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Explicit zero not substituted if later coverage pending.

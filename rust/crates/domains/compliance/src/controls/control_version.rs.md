<!-- Bind exactly one reviewed control edition; planned design only, no implementation claimed. -->

# Ownership

This file owns bind exactly one reviewed control edition for ControlVersion and effective scope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Past approved control does not qualify new scope

# Integration

~~~text
Scoped ControlVersion and effective scope
   ↓
Bind exactly one reviewed control edition
   ↓
Authorized control version review
~~~

# Scalability

Page indexed control version records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior control version status and immutable history.

# Serialization

Versioned scope, ControlVersion and effective scope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Same text divergent editions no interchange.

<!-- Distinguish required procedure status and tested assertions; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish required procedure status and tested assertions for ProcedureVersion and observed execution.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Definition not execution evidence

# Integration

~~~text
Scoped ProcedureVersion and observed execution
   ↓
Distinguish required procedure status and tested assertions
   ↓
Authorized test definition review
~~~

# Scalability

Page indexed test definition records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior test definition status and immutable history.

# Serialization

Versioned scope, ProcedureVersion and observed execution, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** A skipped required step is NotRun.

<!-- Policy identity; planned design only, no implementation claimed. -->

# Ownership

This file owns policy identity from BookId and issuer-owned PolicyId.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Bind identity to issuer and Book, never display number

# Integration

~~~text
Scoped BookId and issuer-owned PolicyId
   ↓
Policy identity
   ↓
Policy registry
~~~

# Scalability

Page scoped identifiers records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by policy registry.

# Errors

UnqualifiedEvidence keeps the original identifiers state unchanged.

# Serialization

Versioned scope, BookId and issuer-owned PolicyId, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Equal policy numbers in two Books yield separate keys.

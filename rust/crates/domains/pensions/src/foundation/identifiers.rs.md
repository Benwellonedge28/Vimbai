<!-- Stable scheme and member identity; planned design only, no implementation claimed. -->

# Ownership

This file owns stable scheme and member identity from SchemeId and stable MemberId.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Amount or display names cannot serve as authoritative migration keys

# Integration

~~~text
Scoped SchemeId and stable MemberId
   ↓
Stable scheme and member identity
   ↓
Member register
~~~

# Scalability

Page scoped identifiers records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by member register.

# Errors

UnqualifiedEvidence keeps the original identifiers state unchanged.

# Serialization

Versioned scope, SchemeId and stable MemberId, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Equal balances never authorize member swaps.

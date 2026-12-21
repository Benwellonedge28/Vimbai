<!-- Intake scope; planned design only, no implementation claimed. -->

# Ownership

This file owns intake scope from ActorScope and requested PolicyRef.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Resolve grants before referenced-party lookup

# Integration

~~~text
Scoped ActorScope and requested PolicyRef
   ↓
Intake scope
   ↓
Intake review
~~~

# Scalability

Page scoped insurance scope records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by intake review.

# Errors

UnqualifiedEvidence keeps the original insurance scope state unchanged.

# Serialization

Versioned scope, ActorScope and requested PolicyRef, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Cross-Book agent receives a nonrevealing refusal.

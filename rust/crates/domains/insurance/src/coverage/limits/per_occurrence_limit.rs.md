<!-- Distinguish zero and unknown coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish zero and unknown coverage from BoundPolicyRef, OccurrenceId and LimitState.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Explicit zero is material; unknown is unresolved

# Integration

~~~text
Scoped BoundPolicyRef, OccurrenceId and LimitState
   ↓
Distinguish zero and unknown coverage
   ↓
Claim assessment
~~~

# Scalability

Page scoped per occurrence limit records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by claim assessment.

# Errors

UnqualifiedEvidence keeps the original per occurrence limit state unchanged.

# Serialization

Versioned scope, BoundPolicyRef, OccurrenceId and LimitState, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Same event at zero covers zero; omitted limit blocks.

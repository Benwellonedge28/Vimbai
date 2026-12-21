<!-- Assign reviewer without applying treatment; planned design only, no implementation claimed. -->

# Ownership

This file owns assign reviewer without applying treatment from ActorRef, context and assignment authority.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Task assignment does not establish treatment or penalty

# Integration

~~~text
Scoped ActorRef, context and assignment authority
   ↓
Assign reviewer without applying treatment
   ↓
Risk reviewer
~~~

# Scalability

Page scoped risk assignment records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by risk reviewer.

# Errors

UnqualifiedEvidence keeps the original risk assignment state unchanged.

# Serialization

Versioned scope, ActorRef, context and assignment authority, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Reviewed task without owner evidence stays unresolved.

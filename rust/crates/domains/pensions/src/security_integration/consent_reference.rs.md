<!-- Scope consent through delivery; planned design only, no implementation claimed. -->

# Ownership

This file owns scope consent through delivery from RecipientRef and ConsentRevision.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Generation-time consent does not substitute for current delivery check

# Integration

~~~text
Scoped RecipientRef and ConsentRevision
   ↓
Scope consent through delivery
   ↓
Release gate
~~~

# Scalability

Page scoped consent reference records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by release gate.

# Errors

UnqualifiedEvidence keeps the original consent reference state unchanged.

# Serialization

Versioned scope, RecipientRef and ConsentRevision, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Revoked recipient gets neither bytes nor metadata.

<!-- Distinguish observed indicator from action; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish observed indicator from action from ObservationId and method edition.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

A fact may trigger review only and cannot assign penalty

# Integration

~~~text
Scoped ObservationId and method edition
   ↓
Distinguish observed indicator from action
   ↓
Follow-up intake
~~~

# Scalability

Page scoped indicator observation records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by follow-up intake.

# Errors

UnqualifiedEvidence keeps the original indicator observation state unchanged.

# Serialization

Versioned scope, ObservationId and method edition, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Threshold indication alone produces no treatment.

<!-- Separate settlement milestones; planned design only, no implementation claimed. -->

# Ownership

This file owns separate settlement milestones from BenefitCut and evidence states.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Journal text and posting status cannot mark receipt settled

# Integration

~~~text
Scoped BenefitCut and evidence states
   ↓
Separate settlement milestones
   ↓
Member status view
~~~

# Scalability

Page scoped settlement status records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by member status view.

# Errors

UnqualifiedEvidence keeps the original settlement status state unchanged.

# Serialization

Versioned scope, BenefitCut and evidence states, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** A posted journal with independent USD40 leaves USD20 pending.

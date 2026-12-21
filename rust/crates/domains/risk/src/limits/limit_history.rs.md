<!-- Freeze historical threshold edition; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze historical threshold edition from LimitCut and versioned policy revision.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Later changes cannot rewrite issued threshold evidence

# Integration

~~~text
Scoped LimitCut and versioned policy revision
   ↓
Freeze historical threshold edition
   ↓
Risk audit
~~~

# Scalability

Page scoped limit history records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by risk audit.

# Errors

UnqualifiedEvidence keeps the original limit history state unchanged.

# Serialization

Versioned scope, LimitCut and versioned policy revision, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Two Book policies remain reproducible after updates.

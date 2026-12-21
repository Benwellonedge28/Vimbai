<!-- Freeze adjudication basis; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze adjudication basis from ClaimCut, RuleVersion and source refs.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Bind proposed approval to evidence, not payment

# Integration

~~~text
Scoped ClaimCut, RuleVersion and source refs
   ↓
Freeze adjudication basis
   ↓
Audit evidence readers
~~~

# Scalability

Page scoped decision basis records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by audit evidence readers.

# Errors

UnqualifiedEvidence keeps the original decision basis state unchanged.

# Serialization

Versioned scope, ClaimCut, RuleVersion and source refs, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Approval USD80 retains USD100 claim basis.

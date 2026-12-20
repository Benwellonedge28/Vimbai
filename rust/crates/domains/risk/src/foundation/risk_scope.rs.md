<!-- Scope risk thresholds by Book; planned design only, no implementation claimed. -->

# Ownership

This file owns scope risk thresholds by book from BookId and approved policy scope.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Policy lookup cannot inherit other Book's approval

# Integration

~~~text
Scoped BookId and approved policy scope
   ↓
Scope risk thresholds by Book
   ↓
Limit evaluator
~~~

# Scalability

Page scoped risk scope records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by limit evaluator.

# Errors

UnqualifiedEvidence keeps the original risk scope state unchanged.

# Serialization

Versioned scope, BookId and approved policy scope, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Same exposure resolves two separate Book thresholds.

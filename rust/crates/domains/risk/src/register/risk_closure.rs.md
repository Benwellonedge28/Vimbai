<!-- Require closure evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns require closure evidence from ClosureRequest and owner receipt.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Reviewed and resolved remain separate; no permanent penalty inferred

# Integration

~~~text
Scoped ClosureRequest and owner receipt
   ↓
Require closure evidence
   ↓
Case status
~~~

# Scalability

Page scoped risk closure records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by case status.

# Errors

UnqualifiedEvidence keeps the original risk closure state unchanged.

# Serialization

Versioned scope, ClosureRequest and owner receipt, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Indication plus review alone leaves case open.

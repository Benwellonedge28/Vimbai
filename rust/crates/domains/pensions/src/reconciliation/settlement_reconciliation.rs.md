<!-- Compare member assignments on replay; planned design only, no implementation claimed. -->

# Ownership

This file owns compare member assignments on replay from MemberIds, allocation receipts and cut.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Require exact member bindings, not equal numbers; no duplicate allocation

# Integration

~~~text
Scoped MemberIds, allocation receipts and cut
   ↓
Compare member assignments on replay
   ↓
Migration auditor
~~~

# Scalability

Page scoped settlement reconciliation records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by migration auditor.

# Errors

UnqualifiedEvidence keeps the original settlement reconciliation state unchanged.

# Serialization

Versioned scope, MemberIds, allocation receipts and cut, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Swapped balances block even with equal row counts.

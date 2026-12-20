<!-- Recheck authorized report release; planned design only, no implementation claimed. -->

# Ownership

This file owns recheck authorized report release from ReportId, recipient and current grant revision.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Approval is retained historically; disclosure blocked after revocation

# Integration

~~~text
Scoped ReportId, recipient and current grant revision
   ↓
Recheck authorized report release
   ↓
Report delivery broker
~~~

# Scalability

Page scoped risk limit report records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by report delivery broker.

# Errors

UnqualifiedEvidence keeps the original risk limit report state unchanged.

# Serialization

Versioned scope, ReportId, recipient and current grant revision, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Revocation response reveals neither title nor payload.

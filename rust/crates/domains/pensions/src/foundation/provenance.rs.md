<!-- Track fund receipt provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns track fund receipt provenance from SourceId, member scope and exact Amount.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Deducted amount and independently observed fund receipt retain distinct sources

# Integration

~~~text
Scoped SourceId, member scope and exact Amount
   ↓
Track fund receipt provenance
   ↓
Contribution audit
~~~

# Scalability

Page scoped provenance records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by contribution audit.

# Errors

UnqualifiedEvidence keeps the original provenance state unchanged.

# Serialization

Versioned scope, SourceId, member scope and exact Amount, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** USD100 deducted never certifies USD100 received.

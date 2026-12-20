<!-- Retain historical aggregate during grant change; planned design only, no implementation claimed. -->

# Ownership

This file owns retain historical aggregate during grant change for ProgrammeState and current reader GrantRevision.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Suspension or revoke not erasure of authorized reports

# Integration

~~~text
Scoped ProgrammeState and current reader GrantRevision
   ↓
Retain historical aggregate during grant change
   ↓
Authorized suspension review
~~~

# Scalability

Page indexed suspension by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous suspension and historical proof.

# Serialization

Versioned scope, ProgrammeState and current reader GrantRevision, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Later revoke blocks names, preserves counts.

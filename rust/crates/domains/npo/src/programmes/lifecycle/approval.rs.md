<!-- Scope recorded programme approval to board cut; planned design only, no implementation claimed. -->

# Ownership

This file owns scope recorded programme approval to board cut for ApprovalOp, ProgrammeRevision and current authority.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Past signatory decision cannot release funds now

# Integration

~~~text
Scoped ApprovalOp, ProgrammeRevision and current authority
   ↓
Scope recorded programme approval to board cut
   ↓
Authorized approval review
~~~

# Scalability

Page indexed approval by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous approval and historical proof.

# Serialization

Versioned scope, ApprovalOp, ProgrammeRevision and current authority, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Removed signer rejected under new board edition.

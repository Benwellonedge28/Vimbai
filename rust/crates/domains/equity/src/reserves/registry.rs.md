<!-- Version reserve data and source mappings; planned design only, no implementation claimed. -->

# Ownership

This file owns version reserve data and source mappings for ReserveId, edition and supporting source cut.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Do not import by matched aggregate alone

# Integration

~~~text
Scoped ReserveId, edition and supporting source cut
   ↓
Version reserve data and source mappings
   ↓
Authorized registry review
~~~

# Scalability

Page indexed registry by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous registry and historical proof.

# Serialization

Versioned scope, ReserveId, edition and supporting source cut, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Changed position edges fail certification.

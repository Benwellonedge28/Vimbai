<!-- Qualify note of approval needs without exercising; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify note of approval needs without exercising for RightScope, record-date version and required consent.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Unrelated vote status cannot substitute consent

# Integration

~~~text
Scoped RightScope, record-date version and required consent
   ↓
Qualify note of approval needs without exercising
   ↓
Authorized approval requirements review
~~~

# Scalability

Page indexed approval requirements by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous approval requirements and historical proof.

# Serialization

Versioned scope, RightScope, record-date version and required consent, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Reserved consent assessed independently of ordinary vote.

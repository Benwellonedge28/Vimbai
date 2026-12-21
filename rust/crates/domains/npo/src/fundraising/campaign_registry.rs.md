<!-- Track aggregate targets and receipts distinctly; planned design only, no implementation claimed. -->

# Ownership

This file owns track aggregate targets and receipts distinctly for CampaignRef, pledged total and verified observation cut.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Campaign status does not assert cash paid

# Integration

~~~text
Scoped CampaignRef, pledged total and verified observation cut
   ↓
Track aggregate targets and receipts distinctly
   ↓
Authorized campaign registry review
~~~

# Scalability

Page indexed campaign registry by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous campaign registry and historical proof.

# Serialization

Versioned scope, CampaignRef, pledged total and verified observation cut, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** 100 pledge and30 observed remain separate measures.

<!-- Keep nonvoting class terms distinct from consent; planned design only, no implementation claimed. -->

# Ownership

This file owns keep nonvoting class terms distinct from consent for ClassTermsRev and reserved-matter proof.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No ordinary vote doesn't suppress reserved consent

# Integration

~~~text
Scoped ClassTermsRev and reserved-matter proof
   ↓
Keep nonvoting class terms distinct from consent
   ↓
Authorized non voting review
~~~

# Scalability

Page indexed non voting by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous non voting and historical proof.

# Serialization

Versioned scope, ClassTermsRev and reserved-matter proof, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Both outcomes independently shown.

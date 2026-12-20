<!-- Separate expected returns and Ledger confirmation; planned design only, no implementation claimed. -->

# Ownership

This file owns separate expected returns and ledger confirmation for ReturnCut and original posting receipt identity.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No authority to execute distribution on candidate result

# Integration

~~~text
Scoped ReturnCut and original posting receipt identity
   ↓
Separate expected returns and Ledger confirmation
   ↓
Authorized return reconciliation review
~~~

# Scalability

Page indexed return reconciliation by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous return reconciliation and historical proof.

# Serialization

Versioned scope, ReturnCut and original posting receipt identity, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Observed receipt30 not posted without matched Ledger outcome.

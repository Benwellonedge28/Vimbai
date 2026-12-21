<!-- Freeze effective and recorded dates independently; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze effective and recorded dates independently for InterestEventRef, EffectiveAt and RecordedCut.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Backdated evidence creates restatement only

# Integration

~~~text
Scoped InterestEventRef, EffectiveAt and RecordedCut
   ↓
Freeze effective and recorded dates independently
   ↓
Authorized effective time review
~~~

# Scalability

Page indexed effective time by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous effective time and historical proof.

# Serialization

Versioned scope, InterestEventRef, EffectiveAt and RecordedCut, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Prior published cutoff preserved.

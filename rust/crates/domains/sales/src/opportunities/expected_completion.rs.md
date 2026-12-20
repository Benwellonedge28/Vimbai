<!-- Store forecast timing separately from actual confirmation; planned design only, no implementation claimed. -->

# Ownership

This file owns Store forecast timing separately from actual confirmation.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Changing forecast cannot rewrite performed date

# Integration

~~~text
Plan estimate and qualified actual ref
   ↓
Store forecast timing separately from actual confirmation
   ↓
Sales pipeline report
~~~

# Scalability

Index or page the scoped expected_completion evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing expected_completion

# Resource safety

Enforce permission before reading and limit expected_completion data to configured bounds; no unsafe Rust

# Errors

Missing or revoked expected_completion evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for expected_completion

# Testing

**Proposed; NotRun.** Forecast date revised, earlier missing actual still missing

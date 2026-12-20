<!-- Store projected amount by exact currency; planned design only, no implementation claimed. -->

# Ownership

This file owns Store projected amount by exact currency.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Expected and confirmed amounts never merge

# Integration

~~~text
Versioned planning evidence and Common Money
   ↓
Store projected amount by exact currency
   ↓
Commercial forecasts
~~~

# Scalability

Index or page the scoped expected_value evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing expected_value

# Resource safety

Enforce permission before reading and limit expected_value data to configured bounds; no unsafe Rust

# Errors

Missing or revoked expected_value evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for expected_value

# Testing

**Proposed; NotRun.** Expected100 alongside actual60 with gap

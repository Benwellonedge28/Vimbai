<!-- Carry reporting segments as versioned labels; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry reporting segments as versioned labels.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Classification cannot manufacture actual performance data

# Integration

~~~text
Scoped segmentation edition and owner actuals
   ↓
Carry reporting segments as versioned labels
   ↓
Sales reporting
~~~

# Scalability

Index or page the scoped customer_segment evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing customer_segment

# Resource safety

Enforce permission before reading and limit customer_segment data to configured bounds; no unsafe Rust

# Errors

Missing or revoked customer_segment evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for customer_segment

# Testing

**Proposed; NotRun.** Missing April data not inferred from segment forecast

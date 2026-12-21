<!-- Distinguish price schedule from actual fee; planned design only, no implementation claimed. -->

# Ownership

This file owns Schedule reference only.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

USD5 fee not recognized because tariff lists that amount.

# Integration

~~~text
Published cost term and separate observed fee proof
   ↓
Distinguish price schedule from actual fee
   ↓
Authorized administrative and historical consumers
~~~

# Scalability

Page protected records under stable owner scope and cursor.

# Determinism

Pin original stable ids, native quantity or currency and policy/version cuts.

# Resource safety

No action or scope expansion inferred from changed or incomplete evidence.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry exact underlying reference and clearly separate proof stages.

# Testing

**Proposed; NotRun.** A USD 5 bank fee is verified; candidate expense has no posted status until qualified receipt. Lose response after posting; lookup by original ID reconciles one receipt rather than a second posting.

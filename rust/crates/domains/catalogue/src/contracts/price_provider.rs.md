<!-- Price provider; planned design only, no implementation claimed. -->

# Ownership

This file owns Read contract for qualified price edition.

# Does not own

This file does not own Sales acceptance or Ledger posting.

# Invariants

Independent current edition cannot reprice accepted history

# Integration

~~~text
Catalogue price source
   ↓
Price provider
   ↓
Sales quote proposal
~~~

# Scalability

Batch price retrieval by authorized snapshot

# Determinism

Pin edition and effective date for replay

# Resource safety

Do not fabricate prices on timeout

# Errors

Missing and expired price distinct

# Serialization

Price edition, exact Money and effective period

# Testing

**Proposed; NotRun.** R1 USD10 remains quote basis after R2 USD12

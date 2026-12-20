<!-- Remaining layer reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns quantity reconciliation for original cost layer.

# Does not own

This file does not own costing policy and ledger posting.

# Invariants

A return links original qualified issue slice and never silently rebases unit price.

# Integration

~~~text
Qualified return receipt
   ↓
Remaining layer reconciliation
   ↓
Inventory layer reconciliation
~~~

# Scalability

Stream lineages per lot with bounded pagination.

# Determinism

Restore exact attributed quantity under frozen basis.

# Resource safety

Reject amount-only matching or double restoration.

# Errors

OriginalIssueMissing, QuantityExhausted.

# Serialization

Distinguish restored quantity from cost amount and policy ref.

# Testing

**Proposed; NotRun.** Return two against original USD3 per unit restores two units and basis USD6, not USD8.

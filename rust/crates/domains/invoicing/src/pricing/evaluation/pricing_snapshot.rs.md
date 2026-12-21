<!-- Issued invoices retain original pre-tax pricing basis; planned design only, no implementation claimed. -->

# Ownership

This file owns frozen accepted price and discount evidence.

# Does not own

This file does not own Catalogue pricing, tax or modifying issued bytes.

# Invariants

Pin selected price edition, approved discount and exact pre-tax amount before issue. Later Catalogue revision may affect new drafts, not issued bytes. Missing or conflicting basis blocks issue rather than choosing current list.

# Integration

~~~text
Qualified price/discount evidence
   ↓
Issued invoices retain original pre-tax pricing basis
   ↓
Issuance and Taxation
~~~

# Scalability

Resolve only referenced scope/editions when paging.

# Determinism

No current-price lookup in historic replay.

# Resource safety

Keep protected evidence reference-only.

# Errors

MissingPriceEdition, ExpiredDiscount, CurrencyMismatch.

# Serialization

Scoped line/price/discount refs and exact Money.

# Testing

**Proposed; NotRun.** USD100 less approved 5 freezes 95 before tax; later price has no effect.

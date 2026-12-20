<!-- Identify exact requested product under seller scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Identify exact requested product under seller scope.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Display name swaps cannot reassign seller order lines

# Integration

~~~text
Qualified Catalogue ref
   ↓
Identify exact requested product under seller scope
   ↓
Buyer line review
~~~

# Scalability

Index or page the scoped product_requirement evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing product_requirement

# Resource safety

Enforce permission before reading and limit product_requirement data to configured bounds; no unsafe Rust

# Errors

Missing or revoked product_requirement evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for product_requirement

# Testing

**Proposed; NotRun.** Two same name products keep seller-specific IDs

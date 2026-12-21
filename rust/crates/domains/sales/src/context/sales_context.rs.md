<!-- Compose scoped order prerequisites; planned design only, no implementation claimed. -->

# Ownership

This file owns Compose scoped order prerequisites.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Profile cannot elevate a principal

# Integration

~~~text
Book scope and Sales intent
   ↓
Compose scoped order prerequisites
   ↓
Workflow preflight
~~~

# Scalability

Index or page the scoped sales_context evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing sales_context

# Resource safety

Enforce permission before reading and limit sales_context data to configured bounds; no unsafe Rust

# Errors

Missing or revoked sales_context evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for sales_context

# Testing

**Proposed; NotRun.** Same order checks under all six profiles

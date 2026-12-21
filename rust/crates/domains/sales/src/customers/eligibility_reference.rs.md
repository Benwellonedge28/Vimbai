<!-- Keep exact action eligibility proof ref; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep exact action eligibility proof ref.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Profile or a past receipt doesn't entitle a current action

# Integration

~~~text
Policy and decision evidence
   ↓
Keep exact action eligibility proof ref
   ↓
Sales guard
~~~

# Scalability

Index or page the scoped eligibility_reference evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing eligibility_reference

# Resource safety

Enforce permission before reading and limit eligibility_reference data to configured bounds; no unsafe Rust

# Errors

Missing or revoked eligibility_reference evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for eligibility_reference

# Testing

**Proposed; NotRun.** Expiry or stale decision blocks protected edit

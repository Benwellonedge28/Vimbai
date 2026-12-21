<!-- Src Integration Books interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `book_reference.rs`, `scope_validation.rs`. The pinned owner design declares `src/integration/books/mod.rs` at line 2542.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`book_reference`, `scope_validation`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `book_reference.rs`, `scope_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Books owner and Access Control
   ↓
Src Integration Books interface composition
   ↓
Departmental scope binder
~~~

# Scalability

No semantic limit is imposed on valid integration/books records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by owning record revision and independently confirmed operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Use safe ports and bounded owner waits; never hold a lock while waiting for authority. Recover by original command identity.

# Errors

Use typed outcomes for OwnerUnavailable / EvidenceMissing / ScopeMismatch / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `book_ref`, `tenant_ref`, `scope`, `authority_revision`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Owner boundaries (NotRun). For a fulfilled internal service of 6 accepted units at USD2.50, produce eligible draft USD15.00 only. Accounting approval plus a draft journal is not posting. Approved stock request, dispatch, physical acceptance, Costing aggregation and financial commitment each require their own evidence. Supplying correct numbers from a different Book cannot qualify. For this module, compare closure over `book_reference.rs`, `scope_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

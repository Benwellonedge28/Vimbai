<!-- Pinned contract query continuation; planned design only, no implementation claimed. -->

# Ownership

This file owns stable authorized projection cursor and completeness.

# Does not own

This file does not own grant expansion or activating editions.

# Invariants

Resume same cut using prior visibility policy and recheck current grant. Changed cut or incompatible visibility fails

# Integration

~~~text
Authorized query and pinned source view
   ↓
Pinned contract query continuation
   ↓
Contract readers
~~~

# Scalability

three-row budget can continue without duplication

# Determinism

pin source/visibility cut and order

# Resource safety

cancel returns incomplete exact count only for visible rows

# Errors

CursorMismatch, AccessRevoked, Incomplete

# Serialization

scope-bound cursor plus explicit completeness enum

# Testing

**Proposed; NotRun.** Pause after three rows, resume no repeats; changed visibility is rejected.

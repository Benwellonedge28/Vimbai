<!-- Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `context/validation` contract for owner ports and Ledger Services workflow. The pinned owner design declares `src/context/validation.rs` at line 228.

# Does not own

This file does not own chart policy, domain accounting treatment, authorization decisions, exact numeric primitives, canonical ledger effects, or database isolation. Read those from their owning services; this module composes them for its declared result.

# Invariants

Refuse inconsistent Book, scope, snapshot, owner or revision tuples before triggering any authoritative side effect. Historic evidence does not carry present authorization; enforce the current caller and scope on resume.

# Integration

~~~text
authenticated caller, approved policy and adapter cut
   ↓
Validation
   ↓
owner ports and Ledger Services workflow
~~~

# Scalability

No semantic limit is imposed on eligible scoped context work. Do not persist credentials in checkpoints; release leases on timeout or cancellation. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Do not persist credentials in checkpoints; release leases on timeout or cancellation. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for Forbidden, ScopeMismatch, ExpiredSnapshot. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with CallerContext, Scope, BookIdentity, PolicyEdition, RecordingCut. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: The same authorized original snapshot exists, but the caller lost Book access between batches. Expected: Refuse continuation without disclosing rows or neighboring-scope IDs. A historical right to inspect is not current right. In this module, restart under the same historical cut after caller access changes and prove no records are disclosed under invalid scope. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

## As built, 2027-01-01

Built in `validation.rs`. Tested by `a_context_whose_parts_speak_of_two_books_is_refused_before_anything_is_read`. The ledger kernel's own types are reused rather than made again.

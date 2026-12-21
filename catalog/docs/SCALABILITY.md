# Ownership

This file owns the design contract for pagination and bounded catalogue generation/review within catalog. Planned owner-local location: `catalog/docs/SCALABILITY.md`. Exact master anchor: `catalog/CATALOG-DESIGN.md:2810`. This is a proposed engineering design, not adopted policy, current executable behavior, or verification evidence.

# Does not own

This file does not own domain algorithms, deployment, ledger semantics, security or authorization, Book activation or actual feature execution; authoritative source owners and XTASK retain their responsibilities.

# Invariants

- Pagination must preserve same pinned snapshot and explicit completeness.
- Preserve scoped identities, exact source edition, authoritative result provenance and review status independently. A missing or unsupported reference remains explicit; it is not a qualified success.

# Integration

```text
pinned source metadata and owner-scoped observations
    ↓
pagination and bounded catalogue generation/review
    ↓
catalogue reader or XTASK verification
```

Producer supplies exact reference scope and revision. The consumer receives a descriptive state or comparison finding, not an instruction to perform an external effect.

# Scalability

No semantic limit is imposed on valid pagination and bounded catalogue generation/review records. Configurable page, temporary storage and review-work budgets may defer or interrupt review; continuation retains the original revision and scope. Explicitly distinguish partial and complete evidence.

# Determinism

Pin source snapshot, identity, declared edition and relevant observation cut before resolving snapshot_ref. Use stable identity order for record comparisons, preserve distinct revisions, and retain unresolved conflicts rather than selecting an arrival-order winner.

# Resource safety

Process only scoped metadata; avoid private configuration, personal records and secret payloads. Cancel bounded review without changing source records. Validate referenced inputs within configured resource budgets and retain incomplete or interrupted status without corrupting previous records.

# Errors

Distinguish missing reference, version or scope mismatch, unsupported schema, conflicting evidence, incomplete observation and unavailable authoritative outcome. Do not synthesize a successful result from absence or unknown status; report the specific invariant mismatch without private diagnostics.

# Serialization

Version a descriptive envelope with `snapshot_ref, cursor_ref, completeness, budget_ref`, source edition, result kind and review status. Identifiers are opaque stable references rather than display labels; digests identify actual bytes where required. Preserve explicit absent, Unknown, NotRun, Blocked, Failed and independently confirmed outcomes without collapsing them.

# Testing

Proposed synthetic case EXT140-525 (NotRun): Abort midway and resume original cursor; no service duplication or inferred absence. Check the named scoped observations before and after comparison and retain exact historical evidence. A result for a changed scope or input revision must not inherit the earlier qualification. No executable test or real operation has been performed.

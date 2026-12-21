# Ownership

This file owns the design contract for new service declaration and reviewed registration reference within catalog. Planned owner-local location: `catalog/docs/lifecycle/REGISTRATION.md`. Exact master anchor: `catalog/CATALOG-DESIGN.md:2828`. This is a proposed engineering design, not adopted policy, current executable behavior, or verification evidence.

# Does not own

This file does not own domain algorithms, deployment, ledger semantics, security or authorization, Book activation or actual feature execution; authoritative source owners and XTASK retain their responsibilities.

# Invariants

- Registration metadata cannot activate an unqualified service.
- Preserve scoped identities, exact source edition, authoritative result provenance and review status independently. A missing or unsupported reference remains explicit; it is not a qualified success.

# Integration

```text
pinned source metadata and owner-scoped observations
    ↓
new service declaration and reviewed registration reference
    ↓
catalogue reader or XTASK verification
```

Producer supplies exact reference scope and revision. The consumer receives a descriptive state or comparison finding, not an instruction to perform an external effect.

# Scalability

No semantic limit is imposed on valid new service declaration and reviewed registration reference records. Configurable page, temporary storage and review-work budgets may defer or interrupt review; continuation retains the original revision and scope. Explicitly distinguish partial and complete evidence.

# Determinism

Pin source snapshot, identity, declared edition and relevant observation cut before resolving service_id. Use stable identity order for record comparisons, preserve distinct revisions, and retain unresolved conflicts rather than selecting an arrival-order winner.

# Resource safety

Process only scoped metadata; avoid private configuration, personal records and secret payloads. Cancel bounded review without changing source records. Validate referenced inputs within configured resource budgets and retain incomplete or interrupted status without corrupting previous records.

# Errors

Distinguish missing reference, version or scope mismatch, unsupported schema, conflicting evidence, incomplete observation and unavailable authoritative outcome. Do not synthesize a successful result from absence or unknown status; report the specific invariant mismatch without private diagnostics.

# Serialization

Version a descriptive envelope with `service_id, declaration_ref, source_ref, review_ref`, source edition, result kind and review status. Identifiers are opaque stable references rather than display labels; digests identify actual bytes where required. Preserve explicit absent, Unknown, NotRun, Blocked, Failed and independently confirmed outcomes without collapsing them.

# Testing

Proposed synthetic case EXT140-542 (NotRun): Service declared but authority review absent; registration stays pending. Check the named scoped observations before and after comparison and retain exact historical evidence. A result for a changed scope or input revision must not inherit the earlier qualification. No executable test or real operation has been performed.

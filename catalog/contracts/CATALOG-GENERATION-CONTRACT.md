# Ownership

This file owns the design contract for input and output envelope of deterministic catalogue materialization within catalog. Planned owner-local location: `catalog/contracts/CATALOG-GENERATION-CONTRACT.md`. Exact master anchor: `catalog/CATALOG-DESIGN.md:1155`. This is a proposed engineering design, not adopted policy, current executable behavior, or verification evidence.

# Does not own

This file does not own domain algorithms, deployment, ledger semantics, security or authorization, Book activation or actual feature execution; authoritative source owners and XTASK retain their responsibilities.

# Invariants

- Exact pinned source snapshot and generator version produce canonical output or typed unresolved findings; no partial success if required source absent.
- Preserve scoped identities, exact source edition, authoritative result provenance and review status independently. A missing or unsupported reference remains explicit; it is not a qualified success.

# Integration

```text
pinned source metadata and owner-scoped observations
    ↓
input and output envelope of deterministic catalogue materialization
    ↓
catalogue reader or XTASK verification
```

Producer supplies exact reference scope and revision. The consumer receives a descriptive state or comparison finding, not an instruction to perform an external effect.

# Scalability

No semantic limit is imposed on valid input and output envelope of deterministic catalogue materialization records. Configurable page, temporary storage and review-work budgets may defer or interrupt review; continuation retains the original revision and scope. Explicitly distinguish partial and complete evidence.

# Determinism

Pin source snapshot, identity, declared edition and relevant observation cut before resolving source_manifest_digest. Use stable identity order for record comparisons, preserve distinct revisions, and retain unresolved conflicts rather than selecting an arrival-order winner.

# Resource safety

Process only scoped metadata; avoid private configuration, personal records and secret payloads. Cancel bounded review without changing source records. Validate referenced inputs within configured resource budgets and retain incomplete or interrupted status without corrupting previous records.

# Errors

Distinguish missing reference, version or scope mismatch, unsupported schema, conflicting evidence, incomplete observation and unavailable authoritative outcome. Do not synthesize a successful result from absence or unknown status; report the specific invariant mismatch without private diagnostics.

# Serialization

Version a descriptive envelope with `source_manifest_digest, generator_version, expected_schema, output_digest, completeness`, source edition, result kind and review status. Identifiers are opaque stable references rather than display labels; digests identify actual bytes where required. Preserve explicit absent, Unknown, NotRun, Blocked, Failed and independently confirmed outcomes without collapsing them.

# Testing

Proposed synthetic case EXT140-588 (NotRun): Regenerate on same sorted source manifest with reordered inputs; exact result digest matches; omit a required source and get Incomplete. Check the named scoped observations before and after comparison and retain exact historical evidence. A result for a changed scope or input revision must not inherit the earlier qualification. No executable test or real operation has been performed.

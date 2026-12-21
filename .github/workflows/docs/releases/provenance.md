# Ownership

This file owns the design contract for workflow build provenance artifact reference within repository engineering and governance. Planned owner-local location: `.github/workflows/docs/releases/provenance.md`. Exact master anchor: `.github/workflows/WORKFLOWS-DESIGN.md:1915`. This is a proposed engineering design, not adopted policy, current executable behavior, or verification evidence.

# Does not own

This file does not own branch mutations, workflow execution, repository settings, CI runs, grant issuance, approval of changes, release publication or actual governance policy; the relevant external provider and repository owner supply authoritative outcomes.

# Invariants

- Run success does not prove artifact provenance without binding.
- Preserve scoped identities, exact source edition, authoritative result provenance and review status independently. A missing or unsupported reference remains explicit; it is not a qualified success.

# Integration

```text
pinned repository observation and declared owner references
    ↓
workflow build provenance artifact reference
    ↓
engineering reviewer or approved repository tool
```

Producer supplies exact reference scope and revision. The consumer receives a descriptive state or comparison finding, not an instruction to perform an external effect.

# Scalability

No semantic limit is imposed on valid workflow build provenance artifact reference records. Configurable page, temporary storage and review-work budgets may defer or interrupt review; continuation retains the original revision and scope. Explicitly distinguish partial and complete evidence.

# Determinism

Pin source snapshot, identity, declared edition and relevant observation cut before resolving workflow_run_ref. Use stable identity order for record comparisons, preserve distinct revisions, and retain unresolved conflicts rather than selecting an arrival-order winner.

# Resource safety

Read only the scoped metadata needed for the check. Keep secrets and private evidence out of artifacts; reference protected results opaquely. No repository or production mutation is performed. Validate referenced inputs within configured resource budgets and retain incomplete or interrupted status without corrupting previous records.

# Errors

Distinguish missing reference, version or scope mismatch, unsupported schema, conflicting evidence, incomplete observation and unavailable authoritative outcome. Do not synthesize a successful result from absence or unknown status; report the specific invariant mismatch without private diagnostics.

# Serialization

Version a descriptive envelope with `workflow_run_ref, source_commit, artifact_digest, evidence_ref`, source edition, result kind and review status. Identifiers are opaque stable references rather than display labels; digests identify actual bytes where required. Preserve explicit absent, Unknown, NotRun, Blocked, Failed and independently confirmed outcomes without collapsing them.

# Testing

Proposed synthetic case EXT140-363 (NotRun): Successful run references another artifact digest; reject binding. Check the named scoped observations before and after comparison and retain exact historical evidence. A result for a changed scope or input revision must not inherit the earlier qualification. No executable test or real operation has been performed.

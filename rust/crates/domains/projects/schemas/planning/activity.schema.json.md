# Ownership

This file owns the design companion for planned `schemas/planning/activity.schema.json`. It defines validation behavior; it is not an active JSON file.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 3610; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Public compatibility applies only when the actual serving implementation and owning repository contract agree. Validate unknown state-changing fields separately from allowed read-only extensions.

# Invariants

Require identity, package, baseline or proposal edition and separate planned/observed start and finish fields. Public compatibility applies only when the actual serving implementation and owning repository contract agree. Validate unknown state-changing fields separately from allowed read-only extensions.

Reconciliation rule: An activity record preserves planned times and observed times independently under an identified baseline proposal edition.

# Integration

```text
authorized Projects input or read-model producer
   ↓
schemas/planning/activity.schema.json
   ↓
Projects parser and applicable repository contract checks
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Admit bounded reads, explicitly report parse-budget exhaustion, and reject before applying any partial change. Do not serialize secrets, unnecessary identities or evidence bodies.

# Errors

Model at least InvalidDocument / UnsupportedVersion. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use versioned JSON with unique field names, stable identifiers and explicit units or presence distinctions. Family fields: `schema_version, stable_scoped_identity, revision, typed_fields`. Reject unsupported controlling versions; never add a runtime configuration or public API route solely from this design.

# Testing

File-specific acceptance (NotRun): An office sorting activity has planned start Monday and observed start Tuesday with observed finish absent; decode and re-encode all three distinctions.

See [R11](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r11). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.

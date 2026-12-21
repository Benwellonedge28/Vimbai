# Ownership

This file owns the design companion for planned `configuration/industries/public-sector.json`. It defines validation behavior; it is not an active JSON file.


Exact planned placement: [pinned master](../../PROJECTS-DESIGN.md) at source line 3590; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Load configuration as data only. Fail closed before activation on unknown controls, unresolved ownership or contradictory scope.

# Invariants

Reference applicable procurement, funding and regulatory authority rather than granting it. Load configuration as data only. Fail closed before activation on unknown controls, unresolved ownership or contradictory scope.

Reconciliation rule: Represent a referenced public procurement requirement edition independently from the project profile and available funding, without evaluating legal compliance.

# Integration

```text
authorized versioned deployment configuration
   ↓
configuration/industries/public-sector.json
   ↓
Projects profile and applicability validation
```

Verify the owning scoped ID and edition before evaluating this boundary; preserve existing callers and wire contracts.

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Admit bounded reads, explicitly report parse-budget exhaustion, and reject before applying any partial change. Do not serialize secrets, unnecessary identities or evidence bodies.

# Errors

Model at least UnsupportedVersion / InvalidBinding. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use versioned JSON with unique field names, stable identifiers and explicit units or presence distinctions. Family fields: `schema_version, definition_id, scope, effective_revision, owner_refs`. Reject unsupported controlling versions; never add a runtime configuration or public API route solely from this design.

# Testing

File-specific acceptance (NotRun): A fictional library catalogue project references procurement rule R2 and lacks a funding record; configuration review returns the R2 reference and funding unresolved, not funded.

See [R08](../../PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md#r08). Status: **NotRun**. Assert the invariant above on a qualified fixture and its nearest rejected counterpart, with no work applied outside this boundary.

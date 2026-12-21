# Ownership

This file owns the `verification` boundary for Departmental `departmental_economics`. Planned Rust target: `src/departmental_economics/verification.rs`. Declared by the [Departmental design](../../DEPARTMENTAL-DESIGN.md) at pinned source line 2185; this target is not an existing runtime implementation.

# Does not own

This file does not own external owner records, Book membership, accounting recognition, cash custody or transfer, or Ledger posting. Preserve existing Accounting departmental APIs as compatibility surfaces, not as proof of qualified authority or financial outcome.

# Invariants

Reject scenarios with hidden FX mixing, absent volume, divergent scope or ambiguous time basis. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match.

# Integration

```text
Accounting and Calculations
   ↓
verification
   ↓
Departmental decision support
```

Resolve owner-qualified inputs before transition. For writes, persist the record and local decision together, and record later independent owner outcomes by original operation ID. Acknowledgement of receipt does not advance an owner-dependent state.

# Scalability

No semantic limit is imposed on valid departmental economics records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by comparison period, scenario or benchmark vintage, stable input ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `scenario_id`, `period`, `currency`, `assumptions_revision`, `result_reference`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

Apply [D135-F](../../DEPARTMENTAL-SERVICE-RESOURCE-ACCEPTANCE-135.md#d135-f) (NotRun) at the `verification` boundary. Replay frozen inputs twice and vary one basis only; qualify only comparable coverage without rewriting past outcomes. Assert the invariant above for both allowed and disallowed inputs, including unchanged owner references on rejection.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/departmental/DEPARTMENTAL-DESIGN.md#L2185) declares this planned path. Nothing here asserts implemented behavior. Extend [D135-F](../../DEPARTMENTAL-SERVICE-RESOURCE-ACCEPTANCE-135.md#d135-f) using only scoped synthetic fixtures:

USD15 over six comparable accepted units yields exact USD2.50. Preserve numerator and denominator; zero accepted units produce Undefined, and mismatched coverage does not qualify.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.

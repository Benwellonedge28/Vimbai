# RESOURCE VERSIONS

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md), §110. No replacement, code or runtime claim.

## Design boundary

Use stable resource ID, immutable edition, generation, predecessor and exact content/source receipt. Publication checks expected generation; changed interpretation requires a revision. Signed views pin the old revision.

## Acceptance and refusal

A revision-3 approval cannot verify revision 4; changed bytes under the same operation ID refuse.


# Ownership

This file owns version history state and provenance.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob 15ef3f521ba305af016d07d4a8b354e033b6540e): The design documents resource versions independently of active state.
Proposed protected behavior: Version metadata must bind scope, previous revision and intended transition separately from state checksum; keep historical values readable under their original schema.

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:272` (`pub fn version_history(`): The compliance module exposes version history separately from mutation.

Reconciliation rule: Retain resource edition identities, including an explicit unresolved interval where one version reference is absent.

# Integration

```text
authorized scoped source evidence
   ↓
version history state and provenance
   ↓
qualified assurance and reporting consumers
```

# Scalability

No semantic limit is imposed on evidence units or historical editions. Charge explicit resource budgets.

# Determinism

Freeze versioned assumptions, scope, units and stable ordering.

# Resource safety

Use bounded Safe Rust and do not hold mutation locks while waiting for other owners.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

# Testing

File-specific proposed acceptance (NotRun): Supply history revisions 1 and 3 for one synthetic record; readback preserves both and reports revision 2 unresolved.

Proposed acceptance IDs ASX03, ASX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

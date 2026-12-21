# SAMPLING MATHEMATICS

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md), §110. No replacement, code or runtime claim.

## Design boundary

Bind a frozen population, method, requested n≤N, qualified seeded generator and ordered selection proof. Keep statistical and judgment samples distinct. Preserve seed provenance privately; do not infer confidence from an unsupported model.

## Acceptance and refusal

Exact same authorized inputs reproduce unique selections. Incomplete source or n>N refuses; a changed population requires its own draw.


# Ownership

This file owns canonical qualified sample selection.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob 6e867d9fd54d6cf8d062a3acce8039f3500868d2): The design separates sampling mathematical rules from engagement decisions.
Proposed protected behavior: Persist algorithm version, seed provenance, population digest and selected IDs; no reread of mutable population and no hidden row limit.

Observed pinned source `rust/crates/domains/audit/src/sampling.rs:41` (`pub fn sample_size(`): The module exposes a dedicated sample size calculation.

Reconciliation rule: Preserve calculation inputs and chosen method independently from resulting sample membership; a size result cannot stand in for actual selected entries.

# Integration

```text
authorized scoped source evidence
   ↓
canonical qualified sample selection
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

File-specific proposed acceptance (NotRun): Two sample calculations return equal sizes for different synthetic parameter editions; expect distinct calculation provenance and no selected membership inferred.

Proposed acceptance IDs ASX01, ASX02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

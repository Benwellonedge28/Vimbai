# POPULATION INTEGRITY

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md), §110. No replacement, code or runtime claim.

## Design boundary

Seal an authorized exact cut with inclusion predicate, distinct audit unit identities and complete coverage. Preserve valid duplicate rows with distinct audit IDs, not ambiguous repeats.

## Acceptance and refusal

If one page of a 103-item source is missing, report incomplete and block sampling. A retry at the same qualified cut seals each unit once.


# Ownership

This file owns authorized seal over complete populations.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob 2b8e998ab527394e8a6057e8ef20a6fc7828fde3): The design requires exact predicate, coverage and audit-unit identity.
Proposed protected behavior: Use cut token plus ordered page key and end proof; reject transient mixed cuts; more than one record may share values but audit-unit IDs must stay unique.

Observed pinned source `rust/crates/domains/audit/src/sampling.rs:125` (`pub fn draw_sample(payload: &Value) -> Result<Value, String> {`): Sampling accepts a supplied population and parameter payload.

Reconciliation rule: Before qualifying sampling coverage, retain an immutable population identity, item identities and completeness declaration; do not treat a draw as full population verification.

# Integration

```text
authorized scoped source evidence
   ↓
authorized seal over complete populations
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

File-specific proposed acceptance (NotRun): Supply population P of three items with two identified and one missing identity; mark population incomplete, not a complete sample basis.

Proposed acceptance IDs ASX01, ASX02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

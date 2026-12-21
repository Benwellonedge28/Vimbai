# LINEAGE

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md), §110. No replacement, code or runtime claim.

## Design boundary

Bind typed edges from exact source editions through procedure versions to findings, with source scope, cut, coverage and evidence grade. Publish required edges with the audit-derived output; original domains retain facts.

## Acceptance and refusal

Partial or externally asserted evidence cannot become independent verification. Check edge and node authorization before returning counts or identities.


# Ownership

This file owns versioned provenance relationships.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob f97f716092619e83b48370b46587e96957ca90b5): The design specifies source lineage for Audit.
Proposed protected behavior: Encode revisioned predecessor and derivation edges; missing ancestor is incomplete, a cycle is invalid and same display ID cannot create an inferred link.

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:291` (`pub fn lineage(`): The compliance module exposes resource lineage separately from other queries.

Reconciliation rule: Ensure reference identity and observed relationship kind remain separate from guessed adjacency between editions.

# Integration

```text
authorized scoped source evidence
   ↓
versioned provenance relationships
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

File-specific proposed acceptance (NotRun): Construct versions V1 and V2 with same label but no explicit lineage edge; lineage output must not invent a predecessor edge.

Proposed acceptance IDs ASX03, ASX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

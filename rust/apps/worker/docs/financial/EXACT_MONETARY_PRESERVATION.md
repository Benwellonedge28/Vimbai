# Ownership

This file owns the planned documentary contract for citation to Common exact-money type contract in workload evidence, located at `rust/apps/worker/docs/financial/EXACT_MONETARY_PRESERVATION.md`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3308 (SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`). Pinned preview: `ad1ab92eba34d692aa4ab992876ee5d7a72c7b52`. This is a proposed administrative/evidence metadata design, not an implementation or operational approval.

# Does not own

This file does not own calculations, conversion or accounting treatment, real enactment, credentials, external communication, agent execution, or financial effects. It may cite an existing owner record but cannot replace the authority of Common, Automation, Application, Runtime, Security, Accounting, Ledger or the cited domain.

# Invariants

- The planned record distinguishes these required documentary fields: `record_ref; common_value_type_ref; currency_ref; revision` (explicit absence where named).
- For the synthetic case “two equal numeric strings in different currencies”, the contract requires: do not infer equality of monetary claims.
- A report is only a report: unresolved provenance or governance cannot be designated as an authorized action or committed effect.

# Integration

```text
synthetic value-type metadata
    ↓
docs/financial/EXACT_MONETARY_PRESERVATION.md documentary contract
    ↓
financial design reviewer
```

# Scalability

No semantic limit is imposed on the number of independent citation to Common exact-money type contract in workload evidence records. The design must preserve owner and revision identity when a review inventory is paginated. An incomplete listing is not a complete evidence set.

# Determinism

For an unchanged inventory and identical fields, the documentary interpretation remains stable. In particular, the fixture's expected interpretation is “do not infer equality of monetary claims”, independent of presentation ordering or labels.

# Resource safety

Review only bounded synthetic metadata; never fetch the referenced live record or load secrets or payloads. Preserve a partial review explicitly when storage or processing budgets are exhausted; do not silently omit unmatched citations.

# Errors

Invalid or incompatible references are documentary discrepancies with record and field context; absence, malformed reference and conflicting revision are distinct. The precise discrepancy to preserve here is the fixture condition “two equal numeric strings in different currencies”. Unknown outcomes remain unknown. No operational error is converted into a success claim.

# Serialization

Specify a versioned record envelope containing `record_ref; common_value_type_ref; currency_ref; revision`, source revision, and explicit review disposition. Preserve opaque identifiers as strings without case folding or label substitution; represent missing fields distinctly from null and empty text. Never serialize credentials or actual authority/effect payloads. This proposes documentary schema fields, not a wire protocol.

# Testing

- `WORKER-DOC-DOCS-FINANCIAL-EXACT-MONETARY-PRESERVATION.MD` — **NotRun (proposed synthetic evidence case)**: two equal numeric strings in different currencies; expected: do not infer equality of monetary claims.
- A fixture round-trip preserves the exact listed fields and their explicit missing/unknown states. No real operations are invoked.

Operational implementation readiness remains **held** until independent owner contracts, governance review, and executed acceptance evidence exist. The source master is a proposed hierarchy; this file adds only the documentary layer stated above.

# Ownership

This file owns the planned documentary contract for reference to recommendation metadata as advisory evidence, located at `rust/apps/worker/docs/integration/INTELLIGENCE_INTEGRATION.md`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3332 (SHA-256 `07ba95d2a2b7d5d2a31626f14c08742d30716dfdede727d7539684d8c514042c`). Pinned preview: `ad1ab92eba34d692aa4ab992876ee5d7a72c7b52`. This is a proposed administrative/evidence metadata design, not an implementation or operational approval.

# Does not own

This file does not own running agents, adopting recommendation or taking action, real enactment, credentials, external communication, agent execution, or financial effects. It may cite an existing owner record but cannot replace the authority of Common, Automation, Application, Runtime, Security, Accounting, Ledger or the cited domain.

# Invariants

- The planned record distinguishes these required documentary fields: `workload_ref; recommendation_ref; evidence_revision` (explicit absence where named).
- For the synthetic case “recommendation report exists but approval citation absent”, the contract requires: mark recommendation non-authoritative.
- A report is only a report: unresolved provenance or governance cannot be designated as an authorized action or committed effect.

# Integration

```text
synthetic advisory report
    ↓
docs/integration/INTELLIGENCE_INTEGRATION.md documentary contract
    ↓
Worker integration reviewer
```

# Scalability

No semantic limit is imposed on the number of independent reference to recommendation metadata as advisory evidence records. The design must preserve owner and revision identity when a review inventory is paginated. An incomplete listing is not a complete evidence set.

# Determinism

For an unchanged inventory and identical fields, the documentary interpretation remains stable. In particular, the fixture's expected interpretation is “mark recommendation non-authoritative”, independent of presentation ordering or labels.

# Resource safety

Review only bounded synthetic metadata; never fetch the referenced live record or load secrets or payloads. Preserve a partial review explicitly when storage or processing budgets are exhausted; do not silently omit unmatched citations.

# Errors

Invalid or incompatible references are documentary discrepancies with record and field context; absence, malformed reference and conflicting revision are distinct. The precise discrepancy to preserve here is the fixture condition “recommendation report exists but approval citation absent”. Unknown outcomes remain unknown. No operational error is converted into a success claim.

# Serialization

Specify a versioned record envelope containing `workload_ref; recommendation_ref; evidence_revision`, source revision, and explicit review disposition. Preserve opaque identifiers as strings without case folding or label substitution; represent missing fields distinctly from null and empty text. Never serialize credentials or actual authority/effect payloads. This proposes documentary schema fields, not a wire protocol.

# Testing

- `WORKER-DOC-DOCS-INTEGRATION-INTELLIGENCE-INTEGRATION.MD` — **NotRun (proposed synthetic evidence case)**: recommendation report exists but approval citation absent; expected: mark recommendation non-authoritative.
- A fixture round-trip preserves the exact listed fields and their explicit missing/unknown states. No real operations are invoked.

Operational implementation readiness remains **held** until independent owner contracts, governance review, and executed acceptance evidence exist. The source master is a proposed hierarchy; this file adds only the documentary layer stated above.

# Ownership

This file owns the planned documentary contract for reported external operation metadata identifier, located at `rust/crates/application/automation-hands/src/integrations/external_operation_identity.rs`.

Source: [AUTOMATION-HANDS-DESIGN.md](../../AUTOMATION-HANDS-DESIGN.md) line 2945 (SHA-256 `4a6f80996da9b79fa01f951f6f235cb91b9a25f56fa070e6ed4e9908cf7af0fe`). Pinned preview: `ad1ab92eba34d692aa4ab992876ee5d7a72c7b52`. This is a proposed administrative/evidence metadata design, not an implementation or operational approval.

# Does not own

This file does not own submitting external actions or payment execution, real enactment, credentials, external communication, agent execution, or financial effects. It may cite an existing owner record but cannot replace the authority of Common, Automation, Application, Runtime, Security, Accounting, Ledger or the cited domain.

# Invariants

- The planned record distinguishes these required documentary fields: `provider_ref; external_operation_ref; reported_revision` (explicit absence where named).
- For the synthetic case “two provider IDs report the same operation label”, the contract requires: preserve provider-qualified reference.
- A report is only a report: unresolved provenance or governance cannot be designated as an authorized action or committed effect.

# Integration

```text
synthetic integration report
    ↓
integrations/external_operation_identity documentary contract
    ↓
integration reviewer
```

# Scalability

No semantic limit is imposed on the number of independent reported external operation metadata identifier records. The design must preserve owner and revision identity when a review inventory is paginated. An incomplete listing is not a complete evidence set.

# Determinism

For an unchanged inventory and identical fields, the documentary interpretation remains stable. In particular, the fixture's expected interpretation is “preserve provider-qualified reference”, independent of presentation ordering or labels.

# Resource safety

Review only bounded synthetic metadata; never fetch the referenced live record or load secrets or payloads. Preserve a partial review explicitly when storage or processing budgets are exhausted; do not silently omit unmatched citations.

# Errors

Invalid or incompatible references are documentary discrepancies with record and field context; absence, malformed reference and conflicting revision are distinct. The precise discrepancy to preserve here is the fixture condition “two provider IDs report the same operation label”. Unknown outcomes remain unknown. No operational error is converted into a success claim.

# Serialization

Specify a versioned record envelope containing `provider_ref; external_operation_ref; reported_revision`, source revision, and explicit review disposition. Preserve opaque identifiers as strings without case folding or label substitution; represent missing fields distinctly from null and empty text. Never serialize credentials or actual authority/effect payloads. This proposes documentary schema fields, not a wire protocol.

# Testing

- `AH-DOC-INTEGRATIONS-EXTERNAL-OPERATION-IDENTITY` — **NotRun (proposed synthetic evidence case)**: two provider IDs report the same operation label; expected: preserve provider-qualified reference.
- A fixture round-trip preserves the exact listed fields and their explicit missing/unknown states. No real operations are invoked.

Operational implementation readiness remains **held** until independent owner contracts, governance review, and executed acceptance evidence exist. The source master is a proposed hierarchy; this file adds only the documentary layer stated above.

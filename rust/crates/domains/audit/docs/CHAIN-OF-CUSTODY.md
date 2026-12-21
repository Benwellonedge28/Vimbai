# CHAIN OF CUSTODY

**Batch 075 implementation handoff reconciliation.** Link original dispatch and both independently verified handovers; avoid inferring title from custody. See [operation contracts](../../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** Custody records retain owner and effective handover lineage; inferred status from amount equality or location is not evidence. See [operation contracts](../../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md), §110. No replacement, code or runtime claim.

## Design boundary

Prepare transfer against exact holder generation, item revision, authorized parties and purpose. Keep pending until destination verification and owner acceptance. Keep copy, custody and access separate.

## Acceptance and refusal

Lost acknowledgment resolves original transfer. Do not reissue to a similarly named but differently scoped recipient or infer permission after restore.


---

## Candidate 109: source-anchored implementation readiness

# Ownership

This file owns evidence custody transitions.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:291` (`pub fn lineage(`): The audit compliance module exposes record lineage separately from event and version-history views.

Revision 63 source observation at 2187ba166dcc (blob 243c583e1cb9cc120a70fa436cee5127c65850bd): The audit subdesign models evidence chain of custody.

Proposed qualified behavior: Distinguish movement of goods from custody of evidence describing goods. Bind digest and control/receipt lineage and don't disclose unrelated metadata.

Revision 54 source observation at 2187ba166dcc (blob 243c583e1cb9cc120a70fa436cee5127c65850bd): The design describes custody and chain evidence.
Proposed protected behavior: Tie each transfer to immutable byte digest and holder transition receipt; unresolved transfer does not assign custody, even if the bytes match.

Reconciliation rule: A custody observation records exact evidence identity, originating record reference and independently observed handoff result as separate metadata; a lineage label alone cannot prove a custody transition occurred.

# Integration

```text
authorized scoped source evidence
   ↓
evidence custody transitions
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

Encode scoped consignment/leg, quantities, condition and cut, independent evidence kind, exact source version and owner receipt.

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

# Testing

File-specific proposed acceptance (NotRun): Given mock evidence E1 with source lineage L1 and a proposed handoff reference H1 without independent observation, show lineage and custody proposal separately; handoff remains unresolved and no external transfer occurs.

Proposed acceptance IDs DLX06, DLX12, DLX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs ASX03, ASX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
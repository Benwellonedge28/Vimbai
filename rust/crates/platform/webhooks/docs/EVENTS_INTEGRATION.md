# Events Integration

**Component:** webhooks. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L2138), pinned Git blob 704efa38de68a7ebafe1236e2f18beb7497926dc. [Reconciled master](../WEBHOOKS-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Consume only admitted source event, exact cursor and origin scope.

## Authority and qualified outcomes

Webhooks owns qualified subscription/dispatch attempts; Events and business domains own facts and effects. Use synthetic destinations only, no live sends. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Webhooks W1: one committed synthetic event, an admitted synthetic endpoint, one logical delivery and independent receiving evidence. Uncommitted event creates zero authority-bearing deliveries. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns authoritative event input and durable intent.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Observed pinned source `rust/crates/platform/webhooks/src/webhooks.rs:258` (`pub fn delivery_totals(rows: &[Value]) -> BTreeMap<String, i64> {`): The webhook delivery tally groups recorded status labels without asserting owner event execution.

Revision 65 source observation at 2187ba166dcc (blob 7b8479e1ca75af6f030394a105aa0591297dc10c): The pinned design gives this subject its own component contract.
Proposed qualified behavior: Use original stable event effects without replay collision; transport scoped to subscriber version and does not change producer source state.

Reconciliation rule: Owner event record, delivery observation and consumer outcome remain distinct evidence categories in an administrative view.

# Integration

```text
authorized scoped connector or event evidence
   ↓
authoritative event input and durable intent
   ↓
qualified consumer or delivery boundary
```

# Scalability

No semantic limit is imposed on eligible observations or deliveries. Bound storage, processing and retransmission explicitly without silent truncation.

# Determinism

Pin stable identity, effective policy, payload type, version and ordering.

# Resource safety

Use Safe Rust, checked bounds, backpressure and active generation fencing.

# Errors

Distinguish invalid, unauthorized, conflict, incomplete and unknown outcome.

# Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

# Testing

File-specific proposed acceptance (NotRun): Synthetic event E has delivery observation D and no consumer evidence; display E and D separately and leave consumer execution unknown.

Proposed acceptance IDs ECX01, ECX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
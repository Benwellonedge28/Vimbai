# Devices

**Component:** offline-sync. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L3088), pinned Git blob 1a19056f38097a29e5c86b4d22fa8ab18c498550. [Reconciled master](../../OFFLINE-SYNC-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Device enrollment binds principal, device proof and admitted privileges separately

## Authority and qualified outcomes

Offline Sync owns queue, transport, replicas and conflict/evidence lifecycle, while source owners keep accepted business state. No local or transport proof substitutes a scoped authority receipt. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Offline O1: two authorized synthetic replica generations with a common original cut and independently observed target state. Two devices under one account retain separate revocation state. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/offline-sync/docs/subsystems/DEVICES.md:8](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/docs/subsystems/DEVICES.md#L8).

Observed source: The pinned owner narrative states the quoted contract boundary. Existing bytes remain unchanged; archived requirements and proposed cases are design-only, not runtime proof.

Required boundary: Separate device-reference identity/generation, current owner eligibility and recorded receipt. Replacing or restoring device metadata never activates prior writer.

**File-specific proposed acceptance (NotRun):** Toy old replica R1 revoked after receipt E1; new device R2 candidate lacks owner qualification. Retain E1 and R2 pending, no activation. OF05/OF11 NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns device registration and writer generation.

## Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

## Invariants

Revision 49 source observation at 2187ba166dcc (blob 0a1767ae82583345694fb01a70acdc0282ca4674): Device design sits alongside membership and sync protocols.
Proposed protected behavior: Device/public-key registration is not a grant; authorize writer under current Book authority and fence replacements.

## Integration

```text
authorized scoped operation and replica evidence
   ↓
device registration and writer generation
   ↓
authorized Book and financial effect consumers
```

## Scalability

No semantic limit is imposed on eligible queued operations, streams or replica revisions. Apply explicit bounded work budgets.

## Determinism

Freeze policy, source cut and exact ordering.

## Resource safety

Use bounded Safe Rust; never hold store locks during external I/O.

## Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

## Serialization

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

## Testing

Proposed acceptance IDs OF05, OF11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

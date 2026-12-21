# Ownership

This file owns authorized dispatch cursor.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:1038](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L1038).

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 46e895a9b571d834480ba1b3e19d2498fad9e024): Planned module named on line 1038 of the pinned master; no implementation at this path.
Proposed qualified behavior: Advance through stable contiguous verified intent results at required stage; stale generation cannot checkpoint.

**File-specific invariant:** Owner-local read/record boundary preserves reported checkpoint result pointer and original dispatch-operation record, with observed coverage separate from durable proof. Distinguish supplied observation, qualified owner outcome and independent coverage; no authority, protected data or effect follows a catalogue/import.

# Integration

```text
authorized scoped connector or event evidence
   ↓
authorized dispatch cursor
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

Proposed acceptance IDs ECX03, ECX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/dispatch/persistence/checkpoint_commit.rs is named in **rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md**, line 1038. No Rust implementation exists at the pinned path.

**File-specific proposed acceptance (NotRun):** Two mock checkpoint metadata records share count but one missing owner receipt reference; mark incomplete, no commit.

Original acceptance trace: `ECX03`. This is design qualification only; execution and owner acceptance remain NotRun.

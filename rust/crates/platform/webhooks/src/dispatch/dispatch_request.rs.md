# Ownership

This file owns trigger dispatch for exact event/version.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:1021](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L1021).

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 46e895a9b571d834480ba1b3e19d2498fad9e024): Planned module named on line 1021 of the pinned master; no implementation at this path.
Proposed qualified behavior: Trigger after committed event and qualified subscription/actor, persist canonical scope/digest and original identity for every intent.

**File-specific invariant:** Owner-local read/record boundary preserves original dispatch-intent identity, exact payload/subscription edition and requested outcome descriptor, not send. Distinguish supplied observation, qualified owner outcome and independent coverage; no authority, protected data or effect follows a catalogue/import.

# Integration

```text
authorized scoped connector or event evidence
   ↓
trigger dispatch for exact event/version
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

Proposed acceptance IDs ECX01, ECX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/dispatch/dispatch_request.rs is named in **rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md**, line 1021. No Rust implementation exists at the pinned path.

**File-specific proposed acceptance (NotRun):** Two fake requests share payload name but different event and subscription versions; reader reports both requested, no dispatch.

Original acceptance trace: `ECX01`. This is design qualification only; execution and owner acceptance remain NotRun.

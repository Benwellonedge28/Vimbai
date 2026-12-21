# Ownership

This file owns current approved scope and durable checkpoint.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:1250](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L1250).

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1250 of the pinned master; no implementation at this path.
Proposed qualified behavior: Restore elapsed budget and confirmed source offsets; recheck revocation and stage schema version, preserve original pending outcomes.

**File-specific invariant:** Owner-local read/record boundary preserves original stream recovery request, supplied checkpoint observation and independent outcome metadata; no resuming or contacting provider. Keep original source identities, edition and supplied independent coverage separate from authority, execution or external outcome. No communication or protected data follows a catalogue read.

# Integration

```text
authorized scoped connector or event evidence
   ↓
current approved scope and durable checkpoint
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

Proposed acceptance IDs ECX07, ECX11, ECX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/streaming/recovery/resume.rs is named in **rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md**, line 1250. No Rust implementation exists at the pinned path.

**File-specific proposed acceptance (NotRun):** Two toy recovery descriptors share cursor count but cite different source cuts and one misses result pointer. Reader reports incomplete and no stream operation.

Original acceptance trace: `ECX07`. This is design qualification only; execution and owner acceptance remain NotRun.

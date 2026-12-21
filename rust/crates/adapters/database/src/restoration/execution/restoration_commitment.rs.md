# Ownership

This file owns restoration commitment for db recovery.

Exact repository placement verified against [pinned master](../../../DATABASE-DESIGN.md) line 2329 for `rust/crates/adapters/database/src/restoration/execution/restoration_commitment.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own financial validation, access grants, replica policy or active writer routing.

# Invariants

Planned module, not implemented at the pin. DATABASE-DESIGN.md line 2329 specifies src/restoration/execution/restoration_commitment.rs.

Required behavior: Activate by compare-and-swap from current to a verified new generation; one writer generation remains authoritative.


Revision 91: Switch active pointer atomically after verification and retain old generation for supported rollback.
Reconciliation rule: Restoration commitment metadata distinguishes proposed generation, expected previous generation and externally observed activation outcome; missing receipt does not indicate successful commitment.

# Integration

```text
authorised storage caller and resolved backend capability
   ↓
restoration commitment for db recovery
   ↓
authorised owner or isolated recovery coordinator
```

# Scalability

No semantic limit is imposed on history length, generation count or eligible operation volume. Page by stable seek position and enforce configurable budgets with explicit resumable failure.

# Determinism

Use pinned scope, schema, evidence revision and stable ordering. Replays cannot depend on arrival time or wall clock without an explicit captured policy input.

# Resource safety

Use Safe Rust only. Stream bounded pages, use checked sizes and release handles on cancellation; committed data and original evidence survive aborted attempts.

# Errors

Distinguish unsupported, invalid scope, conflict, budget exhaustion, unavailable and unknown commitment. Do not infer success from absent evidence or disclose records through errors.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, relevant cut or generation, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

File-specific proposed acceptance (NotRun): A synthetic record names previous G1 and candidate G2 with absent activation reference. Report unknown/pending and preserve known active G1 summary; no actual state changes.

Case trace: [DATABASE-DESIGN.md](../../../DATABASE-DESIGN.md) / DB91-07.

DBX12 (NotRun): Restore generation A after its authority was revoked, while B is live; attempt activation of recovered generation C. Expected: A never resumes writes. C needs fresh authority and atomic generation change; exactly one active writer remains.

DB91-07 (NotRun) in the [owning master](../../../DATABASE-DESIGN.md). Assert the named transition and that refusal leaves the prior cut and owner effect unchanged.


---



### Revision 66: Restoration Commitment

**Planned; NotRun.** `src/restoration/execution/restoration_commitment.rs` is absent from pin `2187ba166dcc`; see [DATABASE-DESIGN.md](../../../DATABASE-DESIGN.md) (pinned blob `fbfa6955562e10e7360695e12d4a8d5a383c5401`, line 2329).

Activate by compare-and-swap from current to a verified new generation; one writer generation remains authoritative.

Acceptance: DBX12 (NotRun): Restore generation A after its authority was revoked, while B is live; attempt activation of recovered generation C. Expected: A never resumes writes. C needs fresh authority and atomic generation change; exactly one active writer remains.

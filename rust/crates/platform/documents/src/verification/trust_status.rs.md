<!-- Verification / trust status; planned design only, no implementation claimed. -->

# Ownership

This file owns the `verification/trust_status` document contract for the authorized verification consumer. Planned source: `rust/crates/platform/documents/src/verification/trust_status.rs`, listed in the [pinned Documents design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities. No protected effect is executed here.

# Invariants

Report what is actually verified, failed, withheld or unavailable; layout indicators don't create authority. Group qualification: Unknown mandatory evidence prevents a qualified grade. Metadata is not content verification, publication, or financial evidence; preserve the exact immutable edition.

# Integration

~~~text
actual artifact and owner-supplied evidence
   ↓
Verification / trust status
   ↓
authorized verification consumer
~~~

# Scalability

No semantic limit is imposed on eligible scoped `verification` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry CheckPlan, ActualEdition, Coverage, AchievedGrade with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** DOC101-05: Given: Two required signers return results attached to different editions, and the offline reader cannot obtain a live status required by policy. Expected: No full-grade result; preserve version mismatch and unknown live status without marking valid or invalid beyond checked facts. Supplemental module check: At src/verification/trust_status.rs, use an isolated fixture for this contract: Report what is actually verified, failed, withheld or unavailable; layout indicators don't create authority. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

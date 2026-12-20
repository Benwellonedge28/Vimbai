<!-- Verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the `redaction/verification` document contract for the authorized derivative consumer. Planned source: `rust/crates/platform/documents/src/redaction/verification.rs`, listed in the [pinned Documents design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md). This source is not implemented at the pinned commit. The pinned owner design declares `src/redaction/verification.rs` at line 938.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Check actual derivative content, text and metadata under approved disclosure policy; drawing a visual cover alone does not suffice. Group qualification: Verify actual derivative, auxiliary text and metadata before disclosure.

# Integration

~~~text
scope-qualified source and current disclosure rules
   ↓
Verification
   ↓
authorized derivative consumer
~~~

# Scalability

No semantic limit is imposed on eligible scoped `redaction` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry SourceEdition, RedactionProfile, DerivativeEdition, Coverage with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** Given: A derivative looks redacted on screen but restricted text remains in its accessible text layer or metadata. Expected: Fail derivative verification and block publication; preserve the authorized original separately.

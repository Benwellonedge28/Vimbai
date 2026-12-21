<!-- Src Lifecycle interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `activation.rs`, `default.rs`, `derecognition.rs`, `dispute.rs`, `extinguishment.rs`, `modification.rs`, `origination.rs`, `recognition.rs`, `settlement.rs`, `state_machine.rs`, `suspension.rs`, `transitions.rs`. The pinned owner design declares `src/lifecycle/mod.rs` at line 295.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`activation`, `default`, `derecognition`, `dispute`, `extinguishment`, `modification`, `origination`, `recognition`, `settlement`, `state_machine`, `suspension`, `transitions`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `activation.rs`, `default.rs`, `derecognition.rs`, `dispute.rs`, `extinguishment.rs`, `modification.rs`, `origination.rs`, `recognition.rs`, `settlement.rs`, `state_machine.rs`, `suspension.rs`, `transitions.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized lifecycle commands and receipts
   ↓
Src Lifecycle interface composition
   ↓
Liability state machine
~~~

# Scalability

No semantic limit is imposed on valid lifecycle records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by scope, obligation effective instant and scoped revision. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Admit writes using expected version and owner authorization; release locks before evidence-provider I/O.

# Errors

Use typed outcomes for InvalidScope / StaleRevision / MissingAuthority / UnsupportedBasis. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `liability_id`, `operation_id`, `expected_revision`, `transition`, `owner_receipt`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Identity, recognition and classification (NotRun). Register contract C revision 2 with verified obligations L1 USD100 and L2 USD50 in the same Book. Replay the identical operation and retain exactly two IDs. Retarget L1's confirmation to another Book or omit qualifying Accounting evidence: retain the prior state without classifying the record as recognized. A report issued at revision 2 remains reproducible after a revision 3 reclassification. For this module, compare closure over `activation.rs`, `default.rs`, `derecognition.rs`, `dispute.rs`, `extinguishment.rs`, `modification.rs`, `origination.rs`, `recognition.rs`, `settlement.rs`, `state_machine.rs`, `suspension.rs`, `transitions.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

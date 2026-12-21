<!-- Src Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `contingent.rs`, `current.rs`, `custom_categories.rs`, `financial.rs`, `liability_classes.rs`, `non_current.rs`, `non_financial.rs`, `reclassification.rs`, `secured.rs`, `taxonomy.rs`, `unsecured.rs`. The pinned owner design declares `src/classification/mod.rs` at line 270.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`contingent`, `current`, `custom_categories`, `financial`, `liability_classes`, `non_current`, `non_financial`, `reclassification`, `secured`, `taxonomy`, `unsecured`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `contingent.rs`, `current.rs`, `custom_categories.rs`, `financial.rs`, `liability_classes.rs`, `non_current.rs`, `non_financial.rs`, `reclassification.rs`, `secured.rs`, `taxonomy.rs`, `unsecured.rs`. Importing the group dispatches no work.

# Integration

~~~text
Owner-approved rules and qualified obligation terms
   ↓
Src Classification module boundary
   ↓
Liability classification
~~~

# Scalability

No semantic limit is imposed on valid classification records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by scope, obligation effective instant and scoped revision. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Admit writes using expected version and owner authorization; release locks before evidence-provider I/O.

# Errors

Use typed outcomes for InvalidScope / StaleRevision / MissingAuthority / UnsupportedBasis. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `liability_id`, `class_ref`, `policy_rev`, `reporting_date`, `decision_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Identity, recognition and classification (NotRun). Register contract C revision 2 with verified obligations L1 USD100 and L2 USD50 in the same Book. Replay the identical operation and retain exactly two IDs. Retarget L1's confirmation to another Book or omit qualifying Accounting evidence: retain the prior state without classifying the record as recognized. A report issued at revision 2 remains reproducible after a revision 3 reclassification. In a synthetic composition fixture, import each previously qualified child (`contingent.rs`, `current.rs`, `custom_categories.rs`, `financial.rs`, `liability_classes.rs`, `non_current.rs`, `non_financial.rs`, `reclassification.rs`, `secured.rs`, `taxonomy.rs`, `unsecured.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

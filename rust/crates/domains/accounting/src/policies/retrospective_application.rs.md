<!-- Accounting retrospective application contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `policies/retrospective_application` Accounting contract for the accounting treatment resolver. Planned source: `rust/crates/domains/accounting/src/policies/retrospective_application.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Require approved restatement basis and retain prior versions and legal entity boundaries. Group qualification: Missing or ambiguous approved policy does not default recognition.

# Integration

~~~text
authorized effective policy set and explicit scope selection
   ↓
Accounting retrospective application contract
   ↓
accounting treatment resolver
~~~

# Scalability

No semantic limit is imposed on eligible scoped `policies` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry PolicyEdition, ApplicabilityWindow, Scope, Decision with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-06 (NotRun). Given: Two active policies give different treatment to the same fact at the effective date, with no declared precedence. Expected: Return ambiguity and send no protected intent. Historic edition remains readable and no reporting basis is silently substituted. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped retrospective application evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `policies/retrospective_application.rs`. Tested by `restatement_stays_within_its_entities`.

# Ownership

This file owns the documentary Intelligence-specific advisory capability descriptor in Intelligence family `capabilities`, work package `capabilities/descriptor.rs`. Its planned documentary record contains capability_ref, input_contract_ref, version_ref. The interface describes supplied public or synthetic analytical references; it does not itself execute a model, change records or make decisions.

Master anchor `rust/crates/platform/intelligence/INTELLIGENCE-DESIGN.md:1312` identifies the exact planned source under pinned preview `ad1ab92eba34d692aa4ab992876ee5d7a72c7b52`. This is an owner-local design-only companion, not source implementation.

# Does not own

This file does not own credential processing, access decisions, private data collection, profiling, operational execution, external contact, monetary calculation, ledger posting, or domain authority. Intelligence references Common and domain/calculation owners where canonical financial or scientific semantics already exist. Reference presence does not constitute authority.

# Invariants

- Descriptor is not grant, activation, or execution authority.
- A supplied reference, hypothesis or descriptor retains its source qualification and declared scope. Unavailable evidence remains explicit.
- Output describes analytical or documentary state; it cannot activate a capability, execute an operation or substitute for independent authoritative evidence.

# Integration

```text
supplied synthetic/public analytical context and documentary references
    ↓
capabilities/descriptor.rs
    ↓
nonbinding advisory descriptor for component review
```

The interface retains original owner references and returns the named descriptor with applicable status and limitations, or a typed unresolved finding. No mutable external state informs a documentary classification.

# Scalability

No semantic limit is imposed on the number of documentary Intelligence-specific advisory capability descriptor entries. Respect explicitly supplied per-context budgets with incremental review, preserving incomplete status when material evidence or child coverage is unavailable.

# Determinism

Identical input versions, scope and references produce the same descriptor; sort unordered identifiers canonically and preserve semantic sequence. Explicit missing or unknown inputs remain distinct from a supplied zero; ambient time or external facts are not substituted.

# Resource safety

Future implementation uses Safe Rust, checked allocation, bounded reference parsing, cancellation and resource release. This design requires no network operations, credentials, private records or persistent mutations; incomplete work yields incomplete evidence.

# Errors

Distinguish malformed input references, missing mandatory provenance, version or scope mismatch, unsupported reporting semantics, contradictory claims, and budget interruption. Preserve original identifiers and never classify an interrupted or unassessed artifact as established.

# Serialization

Use a versioned logical envelope carrying capability_ref, input_contract_ref, version_ref, exact owner references, applicability, source status and limitations. Preserve canonical owner-provided quantity/currency types, and distinguish absent fields from explicit zero. No executable configuration or protected record bytes.

# Testing

Proposed synthetic fixture — C1 described without readiness report; unavailable status unverified.

Assert the module-specific invariant against an altered version, missing required reference and repeated identical context. A missing report cannot be qualified, and a descriptive record must not initiate an action. Acceptance: NotRun.

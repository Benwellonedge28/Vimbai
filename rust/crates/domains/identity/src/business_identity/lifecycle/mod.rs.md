# Ownership

This file owns the descriptive facade for business onboarding, registration/ownership change, reassessment and dissolution observation composition. Exact revised architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 884; source master byte-checked f92f21c. Its direct child design contracts are complete in the composed documentary preview:

- `onboarding.rs.md`: `rust/crates/domains/identity/src/business_identity/lifecycle/onboarding.rs.md`
- `registration_change.rs.md`: `rust/crates/domains/identity/src/business_identity/lifecycle/registration_change.rs.md`
- `ownership_change_binding.rs.md`: `rust/crates/domains/identity/src/business_identity/lifecycle/ownership_change_binding.rs.md`
- `reassessment.rs.md`: `rust/crates/domains/identity/src/business_identity/lifecycle/reassessment.rs.md`
- `dissolution_binding.rs.md`: `rust/crates/domains/identity/src/business_identity/lifecycle/dissolution_binding.rs.md`

This facade composes child interface references only. Child modules retain their separate ownership.

# Does not own

This facade does not own actual identity records, personal information, credential processing, permission or legal decisions, active configuration, operations or runtime behavior, and never duplicates child functionality or external owner components.

# Invariants

- Lifecycle stage/changed evidence is distinct from verification and legal status; record history survives described dissolution.
- A facade's documented surface consists of the exact named child references above; no extra member is inferred, and closed coverage is documentary only.
- Child evidence/status remains independently attributable by scope and edition.

# Integration

```text
domain identity synthetic typed-descriptor consumer or producer
    ↓
business_identity/lifecycle documentary facade
    ↓
exact owner-local child contracts listed in Ownership
```

# Scalability

No semantic limit is imposed on the number of independently scoped facade observations, reference descriptions or child-specific evidence entries. The facade is composition rather than runtime or physical resource management.

# Determinism

The same named child interface scope, reference editions and reported states retain the same meaning. A missing child contract would break documentary closure; a favorable result in one child cannot be promoted to any other.

# Resource safety

Review uses only synthetic reference descriptions. No actual identity, credentials, policy data, endpoints, accounting record, evidence contents or live operations. Child owners retain actual resource policies.

# Errors

An unresolved child reference, missing owner observation or incompatible scope remains an explicit documentary gap; no successful runtime, authorization or completeness claim follows. Do not hide missing child status in an aggregate label.

# Serialization

The facade design names child contract references and their independent edition/scope/result labels; it does not define a new shared wire model, persistence, or any credential/identity payload.

# Testing

Proposed facade-closure case `ID142-FACADE-7317` — NotRun: Mock business reported registered and new ownership observation, reassessment Pending. Historical results remain old scope. Documentary direct-child path presence was separately checked for the above list; proposed semantic acceptance/runtime tests remain NotRun.


---

## Decision supplement ID146 — proposed owner-local preservation (not adopted)

Predecessor SHA-256: `bc6cdb5e93dcc66e66ead7bb8384f0b64ef79a96349bd5959730cace1afd7e89`.
Exact canonical source companion: `rust/crates/domains/identity/src/business_identity/lifecycle/mod.rs.md` (revised master line 884).
Proposal basis: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` lines 884–889,2748, `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` named roles: rust/crates/domains/identity/src/kyb/lifecycle/closure.rs (940). Both original master documents remain source references. This supplement proposes a documentary contract; owner approval, compatibility review and actual implementation remain separate.

### Ownership

This file owns the following proposed refinement of its existing documentary role: Preserve the separately observed business case lifecycle outcome, including case closure, without adding a duplicate KYB tree. Compose BusinessCaseClosureObservation {business_case_ref, case_revision, owner_reported_closure_state, owner_result_ref?, closure_reason_ref?, prior_assurance_result_ref?, unresolved_ownership_refs}. This is an additional composition contract, not a claim that a named child implements closure. A proposed future child is business_identity/lifecycle/closure.rs only if owner-approved implementation review requires separation; the current composition remains singular.

### Does not own

This file does not own authentication credentials, real personal information, legal or operational authority, biometric methods or data, protected record processing, actual screening, payment or accounting effects, active policy/configuration or data mutation. It creates no duplicate authority, new dependency, active route or runtime operation. Existing implementation and prior documentation remain unchanged pending coordinated approval.

### Invariants

Keep original scope, record identity, source revision and independent authority evidence distinguishable. Input case lifecycle revision, external owner observation, independent entity registration/dissolution state and ownership evidence refs. Output scoped closure observation with retained prior result references; missing result Unresolved. Distinct from dissolution, withdrawal, deletion or current registration. Unknown, missing, qualified current and historical states remain distinct. No inferred owner result from mere presence of a reference.

### Integration

```text
synthetic owner-attributed observations and exact scoped references
    ↓
business_identity/lifecycle/mod preservation observation adapter (proposed)
    ↓
documentary consumer / authorized owner-evidence result
```

Input case lifecycle revision, external owner observation, independent entity registration/dissolution state and ownership evidence refs. Output scoped closure observation with retained prior result references; missing result Unresolved. Distinct from dissolution, withdrawal, deletion or current registration. The external authority remains responsible for its own result and any real effect.

### Scalability

No semantic limit is imposed on the number of legitimate scoped reference records by this proposal; bound resource use and work by explicit policy, preserve completeness and cancellation status.

### Determinism

Pin typed record identities, owner evidence revisions, requirement edition and subject/purpose scope; compare identical reference inputs and source snapshots deterministically. Do not infer a result from unavailable external observations.

### Resource safety

Future Safe Rust implementation, bounded reference validation and cleanup; no raw biometric/credential material, protected contents, live data access, external calls or actual state changes in this documentary proposal.

### Errors

Distinguish missing owner result, incompatible scope/revision, ambiguous mapping, unknown required semantics and incomplete work. Preserve original identity and history and return explicit unresolved observation, not success or authorization.

### Serialization

Version only the proposed typed opaque reference record. Retain original owner, scope, identity, edition, attributed result and explicit unknown status; no personal payload, private evidence content, executable instructions or inferred authority.

### Testing

**Proposed; NotRun.** ID146-KYB-01: a synthetic entity remains registered and active while case C1 is closed; assert independent state, retained historical assurance and unresolved ownership reference. Case C2 has a requested closure but no owner result: not recorded as closed; no authority or financial effect inferred. Compare exact record identities, scope, source revision and independent observation state; no runtime or production qualification asserted.

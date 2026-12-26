# Standards Adoption Contract

Batch 45 — proposed design contract; not implemented or D4-qualified.

## Traceability
CO-09 / DA-19; OVL-074, OVL-149, OVL-154, OVL-187. Existing register identifiers retained. Repository baseline a8b5ac33941a5a008718c45c6771f0d78de503d3; original specialist design blob 15f8923e25d4163a8f2c3c89e8f33e550484bbed; opening sections inspected only.

## Inputs
Issuer identity, edition, provision reference, jurisdiction reference, adoption evidence, valid interval and knowledge cutoff. All references resolve against explicitly supplied immutable snapshots.

## Operation and output
Return edition and adoption evidence separately; preserve supersession and withdrawal; do not decide accounting recognition or legal applicability. Canonical result includes snapshot identifiers, policy edition, provenance and typed status. No network, database writes or implicit wall-clock access.

## Failure contract
Reject unresolved issuer or edition; return ambiguity for overlapping adoption claims; never substitute latest edition. Resource exhaustion returns explicit failure without partial authoritative results; caller supplies resource policy.

## Dependency and ownership
Jurisdiction supplies authority identity; Calendar supplies intervals; Accounting selects applicable policy. No reverse dependency from root into specialist implementation. No new candidate file identifiers allocated by this supplement.

## Acceptance and verification
Test withdrawn edition lookup, conflicting adoption, future publication exclusion and historical replay. Verify canonical bytes across locales and supported platforms, checked resource bounds, and unchanged historical results after snapshot update. Tests are required, not executed.

## Migration gate
Inventory actual consumers, compare complete original specialist design, approve interface and dependency graph, then implement and run conformance tests before retiring any compatibility path.


## Batch 66 — Temporal and historical qualification

TC-05 distinguishes publication, effective date and jurisdiction adoption; retroactive editions require separate as-known and restated views.


## Batch 72 policy qualification
CP-03/04 require explicit edition and scope, never latest substitution. See `assurance/CONFIGURATION-POLICY-EXTENSIBILITY-QUALIFICATION.md`.

## Batch 113 — Standards and adoption interface closure

Fresh evidence: `rust/crates/domains/accounting/src/standards.rs`, blob `e9d3c383d375815a9db61c4bd7807cfec0b557d6`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, first 19,000 characters. Embedded catalogue, empty unknown requirements, IFRS/USD defaults, 1,000-row retrieval, default asset category, delete/create configuration and policy replacement observed. Module documentation describes default-pass checks and replacement history; check body not inspected in this batch. Transaction atomicity not established. Preserve Book scope and separate metadata from accounting decisions.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-223 | `src/standards/adoption/jurisdiction.rs` | Bind adoption to jurisdiction, authority instrument, entity scope and edition; conflicting claims remain candidates. |
| FC-224 | `src/standards/adoption/mod.rs` | Expose adoption queries without asserting legal applicability. |
| FC-225 | `src/standards/editions/mod.rs` | Expose immutable editions and amendment references. |
| FC-226 | `src/standards/editions/validity.rs` | Separate publication, effective and recorded times; reject invalid intervals. |
| FC-227 | `src/standards/identity/issuers.rs` | Identify issuer by namespace and authority evidence, not display name. |
| FC-228 | `src/standards/identity/mod.rs` | Expose issuer and standard identity types; no implicit alias equivalence. |
| FC-229 | `src/standards/mod.rs` | Facade exposes metadata and evidence only, not accounting policy execution. |
| FC-230 | `src/standards/policy/evidence.rs` | Bind capability evidence to requirement revision, implementation version and scope; absence is unknown. |
| FC-231 | `src/standards/policy/mod.rs` | Expose evidence contracts without issuing compliance verdicts. |
| FC-232 | `src/standards/provisions/mod.rs` | Expose provision references and amendment granularity. |
| FC-233 | `src/standards/provisions/references.rs` | Preserve stable provision identity across editions only with explicit mapping. |
| FC-234 | `src/standards/registry/mod.rs` | Expose snapshot validation and lookup, not persistence. |
| FC-235 | `src/standards/registry/validation.rs` | Reject duplicate conflicting identities, dangling references and invalid dates; preserve unknown fields explicitly. |
| FC-236 | `src/standards/relationships/mod.rs` | Expose typed relationships without assuming equivalence. |
| FC-237 | `src/standards/relationships/supersession.rs` | Supersede only explicitly targeted provisions and intervals; preserve unaffected provisions. |

### Semantic and ownership contract

Publication, adoption, effectiveness, entity applicability, implementation capability and demonstrated compliance are independent. Standards owns issuer/edition/provision identity and adoption evidence; Jurisdiction owns authority claims; Calendar validates time; Security authenticates evidence; Storage persists snapshots; Accounting owns recognition and policy; Compliance assesses evidence; Audit independently assures; Ledger Core commits records. Unknown or unavailable requirements must not produce a passing assessment. Preserve historical configurations and assessments; atomic migration belongs to consuming services. Reference content licensing and redistribution permission must be tracked independently of metadata. No new dependency edges or status promotions.

### Reference verification and pending acceptance

Executed 144 synthetic Python comparisons: 24 permutations of four provision revisions across six effective/recorded cutoff scenarios, compared with explicit expected revision pairs. All passed. The model assumes monotonically numbered revisions and no competing claims; it is not a general adoption engine or Rust test. Pending: partial supersession, conflicting adoption, unknown issuer, missing offline edition, unauthorized evidence, unsupported capability, empty versus unknown requirements, invalid intervals, resource exhaustion, historical replay. All 187 incomplete contracts retain status.

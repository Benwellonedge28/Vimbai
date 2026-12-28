# Batch 242 — Common consumer independence and universal assurance

Status: owner-directed assurance scope refinement; design only. Baseline Batch 241, repository evidence pinned to 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. No fresh source fetch or Rust execution in this batch. Preserve frozen architecture, canonical contracts and dependency graph. Accounting independently reconciled; Ledger Core unchanged.

## Authority and scope
Common supplies generic mechanisms, validated values and versioned contracts. It does not identify, register, dispatch on or import consuming domains. A new compatible consumer requires no changes to Common. Business policies are caller-owned; generic algorithms accept explicit validated semantic inputs. Pure calculations do not require consumer databases or runtime services. Reference-data services, where needed, use qualified generic interfaces rather than consumer identities. Safe Rust, typed errors, explicit resource policies, exact arithmetic and deterministic semantics remain mandatory.

## Reconciliation with inherited evidence
PUBLIC-INTERFACE-CONTRACT.md PI-01–08 remains controlling: opaque validated types, exact operations, explicit errors, one Money authority, historical bytes, compatibility and executable tests. G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md previously required cohort cutover; G7-INDEPENDENT-ARCHITECTURAL-ADMISSION.md includes complete call-site inventory and cutover. This addendum narrows those conditions for independent Common admission only: preserve public compatibility through generic contract fixtures; complete cohort inventories and approved cutover remain mandatory for affected migration and legacy retirement, not for independent additive Common readiness. Historical gate documents and evidence digests remain unchanged. No gate closed; independent review must ratify this scope distinction before admission.

## Universal conformance matrix
| ID | Requirement | Proposed executable evidence |
|---|---|---|
| CI-01 | No hardcoded consumer identities | Review source and feature/configuration keys for consumer-specific dispatch |
| CI-02 | No reverse dependency | Inspect resolved Cargo graph for each supported feature set and target |
| CI-03 | No consumer registration | External fixture crate constructs and uses primitives without registration |
| CI-04 | Generic interfaces | Two independent synthetic consumers compile against same public API |
| CI-05 | Business policy external | Vary valid policy inputs without changing provider code |
| CI-06 | Validated policy inputs | Reject invalid scale, currency, rate, date and budget |
| CI-07 | Extensibility | Add third synthetic consumer; Common source digest unchanged |
| CI-08 | Independent tests | Build and test Common without domain crates |
| CI-09 | Pure computation | Run deterministic arithmetic without network, database or service credentials |
| CI-10 | Typed errors | Distinguish zero, missing, malformed, undefined and resource exhausted |
| CI-11 | Version evolution | Compile legacy public API fixtures and test historical wire editions |
| CI-12 | Separate readiness | Record provider, migration and integration decisions independently |

Fixtures are test-only proposals, not new canonical source paths or production dependency edges. Tests must include allocation conservation and termination, zero division, exact lexical decoding, historical six-decimal wire boundary, calendar validity, dimensional consistency, approximation bounds, cancellation and resource exhaustion. Use independent expected values; no self-referential oracle. Legacy wrappers cannot silently change meaning; retirement requires actual consumer evidence.

## Readiness tracks
G1 numerical ownership; G2 exact Money/wire; G3 generic interface binding (retain all 126 prerequisite routes); G4 specialist conformance; G5 provider independence and compatibility; G6 operational assurance; G7 independent admission. All open. Existing 487 canonical contracts, 15 unadmitted numerical candidates, and historical prerequisite assessments preserved. Consumer migration track retains all prior findings, including Costing, Store and Invoicing; unfinished invoice inspection is deferred to domain reconciliation. Integration track requires actual deployed compatibility and authoritative posting verification. No release claim follows from provider-only readiness.

## Next
Qualify the existing public facade and manifest against CI-01–12 at the pinned repository revision, then derive executable generic conformance requirements from existing canonical contracts. Do not restart consumer-by-consumer review. No implementation authorization, source modification, dependency admission, or Rust test execution in this batch.

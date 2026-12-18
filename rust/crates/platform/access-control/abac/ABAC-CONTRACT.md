# ABAC contract: typed evidence and rule outcomes

**Proposed at Vimbai `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`; tests Not Run.** Named in Access Control Design §21. §§22–32, 57–58, 61 and 64 govern the existing `vimbai_abac` package. Current anchors are `src/decision.rs`, `src/operator.rs`, `src/rule.rs` and `src/store.rs`. No new interface or rule store is approved by this draft.

## Inputs and evaluation order

Require an exact canonical operation and scope, evaluation instant, immutable rule-set revision, approved attribute schemas, scope/freshness/provenance references for required facts and a configured evaluation budget. Owners supply their facts; free-form request metadata and prior recorded decisions are not trusted substitutes. Validate the operation and applicability then verify referenced facts, including required source, scope, type, validity interval, version and any sensitivity constraints. Only then evaluate applicable typed comparisons under the configured budget. Use exact approved representations for numerics; never silently coerce strings, floats, unknown identifiers or missing values into qualifying facts. An optional attribute missing in a rule with explicit semantics is distinct from malformed required evidence.

Preserve current bounded decision precedence from `src/decision.rs`: applicable deny, then approval, then warning and allow, then applicable declared default. This describes evaluation within the ABAC component. A warning or default allow does not satisfy mandatory evidence, bypass a known denial, or meet a protective obligation. Where incompleteness prevents a qualified decision, no positive evidence is emitted; an already authoritative denial stays non-authorizing. Budget/refusal never falls through as if all rules were cleanly evaluated. No method here marks an obligation fulfilled. Expose only a scoped, revocable outcome and policy-approved diagnostic; avoid logs containing raw attributes, secret values or private comparisons.

## Mutation and compatibility

The ABAC rule-set owner validates each candidate against the registered schemas and supported operators, applicability bounds, explicit decision precedence and expected existing revision. Publish only after authorized persistence acknowledgement; keep the prior revision active on validation/refusal. The existing compatibility facade and published fields such as `allowed` and `obligations` remain available where required, without becoming a protected authorization contract. The consumer must preserve outstanding obligations and distinct incomplete, inapplicable and refused outcomes. A required attribute projected from unknown legacy JSON is unqualified, not a harmless non-match for protected execution. Enforcement and approval completion remain outside this crate.

## Acceptance (Not Run)

| Fixture | Independent outcome |
|---|---|
| Same context matches a scoped allow and deny | Deny under the approved ABAC precedence regardless of stable rule order; no positive result handed off or protected effect. |
| Scoped allow plus approval requirement | Pending obligation survives projection even if a compatibility shape reports eligibility; no protected dispatch until the workflow/Security owners attest satisfaction. |
| Replace only one required typed value with the same display string from an unapproved origin | Qualified positive output disappears; record the missing attestation reason internally without revealing private contents. |
| Same rule and typed evidence with exhausted configured budget | No partial grant or allow default. Compare complete evaluation against the former bound; only a new evaluated snapshot may retry. |
| Publish malformed rule against an expected revision, then a valid variant | Malformed candidate leaves stored/current revision unchanged; valid candidate becomes current only after owner acknowledgement. |

Reviews must identify exact approved attribute producers, schema and policy version semantics, compatibility callers and each qualified consumer before release.

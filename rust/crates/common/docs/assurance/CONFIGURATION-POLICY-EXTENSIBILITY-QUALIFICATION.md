# Configuration, policy and extensibility qualification — Batch 72

Status: proposed design, not implemented or D4-qualified. Scope: Common only. Existing OVL, CO, DA and FC registers remain unchanged.

## Repository evidence
Pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`. Fresh reads: `src/currencies.rs` blob `13388348dddf5744e8a45cab3c223aea784210bc`; `src/lib.rs` blob `73ad8040a697df04af553b24bb660f5b624d1a4a`. Prior `src/fx.rs` blob `dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18`. Currency fallback, target minor-unit rounding, binary variance and environment secret lookup are present; fixed 5% gap threshold is prior evidence. No runtime tests.

## Contracts

### CP-01 — Policy identity

Requirement: Immutable typed policy ID, edition, scope and digest; resolve once per calculation.

Failure: Missing or ambiguous edition rejects execution.

Acceptance: Replay after policy replacement yields original result.

### CP-02 — Precision

Requirement: Separate exact arithmetic, calculation rounding, currency display and six-decimal journal boundary.

Failure: No implicit fallback or intermediate quantization.

Acceptance: JPY, KWD and unknown code; exact sub-minor-unit calculation.

### CP-03 — Jurisdiction

Requirement: Resolve authority and applicability using effective and recorded dates.

Failure: Conflicting claims return typed ambiguity.

Acceptance: Two jurisdictions and retroactive amendment replay.

### CP-04 — Standards

Requirement: Select edition and adoption through existing standards contracts.

Failure: Unsupported edition cannot silently substitute latest.

Acceptance: Same inputs under two explicitly selected editions.

### CP-05 — Variance

Requirement: Domain supplies favorable direction and neutral treatment; Common compares exact values.

Failure: Absent semantic direction rejects classification.

Acceptance: Zero, positive and negative under cost and revenue policies.

### CP-06 — Thresholds

Requirement: FX warning threshold is explicit policy with source and unit; retain historical 5% only as named legacy policy.

Failure: Invalid negative threshold or nonpositive rate rejected.

Acceptance: Boundary equality and distinct thresholds; no posting policy inferred.

### CP-07 — Resource budgets

Requirement: Runtime supplies validated budget; Common checks work and output growth.

Failure: Exhaustion typed, never truncate or reduce precision.

Acceptance: Same admitted result on mobile and server.

### CP-08 — Extension contracts

Requirement: Versioned capability identifiers and typed schema; no arbitrary executable policy in Common.

Failure: Unknown critical capability rejects processing.

Acceptance: Unknown optional metadata preserved without semantic effect.

### CP-09 — Configuration precedence

Requirement: Application resolves authorized scope and explicit overrides; Common receives immutable resolved values.

Failure: No implicit environment lookup during calculation.

Acceptance: Conflicting overrides rejected; identical snapshot across workers.

### CP-10 — Secret isolation

Requirement: Deployment/security owns secret acquisition; preserve existing alias precedence during migration.

Failure: Missing secret handled by owning service; never log value.

Acceptance: Injected lookup compatibility and absent/blank aliases.

### CP-11 — Activation and rollback

Requirement: Runtime/storage atomically publish validated policy bundles; Common pins edition.

Failure: Failed activation leaves prior edition available.

Acceptance: Concurrent readers see one edition; historical replay survives rollback.

### CP-12 — Qualification

Requirement: Conformance binds policy digest, input, result and algorithm version; independent oracle.

Failure: Unverified policy cannot claim production qualification.

Acceptance: Cross-language vectors and negative cases for all prior contracts.

## Specialist applicability
- Currency: pin denomination and quantization; reject missing mandatory policy and retain edition in evidence.
- Units: pin conversion edition; reject missing mandatory policy and retain edition in evidence.
- Calendar: pin calendar convention; reject missing mandatory policy and retain edition in evidence.
- Jurisdiction: pin authority scope; reject missing mandatory policy and retain edition in evidence.
- Standards: pin adoption edition; reject missing mandatory policy and retain edition in evidence.
- Classification: pin scheme edition; reject missing mandatory policy and retain edition in evidence.
- Commodities: pin grade catalogue; reject missing mandatory policy and retain edition in evidence.
- Internationalisation: pin locale edition; reject missing mandatory policy and retain edition in evidence.
- Financial instruments: pin instrument convention; reject missing mandatory policy and retain edition in evidence.
- Contracts: pin term convention; reject missing mandatory policy and retain edition in evidence.
- Economic events: pin occurrence taxonomy; reject missing mandatory policy and retain edition in evidence.
- Market data: pin observation selection; reject missing mandatory policy and retain edition in evidence.
- Valuation: pin measurement basis; reject missing mandatory policy and retain edition in evidence.
- Financial mathematics: pin solver tolerance; reject missing mandatory policy and retain edition in evidence.
- Statistics: pin estimator and missingness; reject missing mandatory policy and retain edition in evidence.
- Actuarial: pin mortality and projection assumptions; reject missing mandatory policy and retain edition in evidence.

## Boundaries and migration
Common validates typed resolved policies; application authorizes and resolves them; runtime supplies budgets; storage publishes editions; security owns secrets; wire decodes; ledger core owns posting invariants. Do not add a second policy engine. Inventory consumers before deprecating existing helpers; compare legacy and new results, require explicit migration for changed semantics, retain historical replay. No new FC candidates or dependency edges admitted.

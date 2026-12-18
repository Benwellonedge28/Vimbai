# ACT-BENEFITS-HANDOFF

**Lane:** Common Actuarial and other canonical owner delegation. **Status:** Proposed · **Fixture:** NotRun.

[Source design](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md) · [Calculations master at the pin](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/CALCULATIONS-DESIGN.md) · [Ownership/admission matrix](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reconciliation/FORMULA-OWNERSHIP-MATRIX.md)

## Required behavior

Consume qualified Payroll/Pensions fact and model inputs; canonical Actuarial owns evaluation, no entitlement or effect.

## Refusal and acceptance boundary

BenefitModelInputsIncomplete prevents qualified estimate.

Use canonical Common definitions and owner-approved inputs. A matching equation, solver or data type must delegate to its authoritative owner. An unavailable canonical API is a migration blocker. A residual Calculations composition stays unapproved until distinct reuse, semantic non-duplication, owner review and consumer parity are evidenced. No operative rules, persistence, external access, authorizations, postings or regulatory filing from these fixtures. The contract does not qualify a new Common change.

## Acceptance fixture

Changed participant fact produces distinct qualified scenario, zero payroll, posting or entitlement effects.

Record scope, source and method edition, exact input and result (or declared approximation bounds where required), independent oracle and executed status. Report absence of supporting evidence as NotRun, not Pass.

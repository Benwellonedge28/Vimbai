# TAX-VAT-COMPONENTS

**Lane:** Tax numerical handoff; Taxation or Regulatory selects supplied policy. **Status:** Proposed · **Fixture:** NotRun.

[Source design](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/TAX-CALCULATIONS-DESIGN.md) · [Calculations master at the pin](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/CALCULATIONS-DESIGN.md) · [Ownership/admission matrix](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reconciliation/FORMULA-OWNERSHIP-MATRIX.md)

## Required behavior

Compute exact supplied classifications and synthetic rates with declared line-vs-total quantization.

## Refusal and acceptance boundary

VatTreatmentMissing is neither exempt nor zero-rated.

Use canonical Common definitions and owner-approved inputs. A matching equation, solver or data type must delegate to its authoritative owner. An unavailable canonical API is a migration blocker. A residual Calculations composition stays unapproved until distinct reuse, semantic non-duplication, owner review and consumer parity are evidenced. No operative rules, persistence, external access, authorizations, postings or regulatory filing from these fixtures. The contract does not qualify a new Common change.

## Acceptance fixture

100 at synthetic 10% yields 10; blank treatment refuses.

Record scope, source and method edition, exact input and result (or declared approximation bounds where required), independent oracle and executed status. Report absence of supporting evidence as NotRun, not Pass.

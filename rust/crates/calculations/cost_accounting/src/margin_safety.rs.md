# Margin-of-safety models

Pinned source: [rust/crates/calculations/cost_accounting/src/margin_safety.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/margin_safety.rs). Git blob `f37e4ee41b2bfecb0de6d326f8566f9f7f10e507`.

**Observed at the pin.** margin_of_safety subtracts break-even amounts guarding nonpositive denominators; margin_from_basic_data derives break-even from positive contribution; sales_for_target_mos returns infinity at targets100% or more.

**Implementation and preservation contract.** Preserve inclusive risk thresholds and existing numeric surface; define nonfinite wire handling independently and never report modeled sales as actual.

**Acceptance and floor.** Current100 vs break-even80 low, vs90 medium; nonpositive contribution fallback and target100 infinity on numeric interface.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

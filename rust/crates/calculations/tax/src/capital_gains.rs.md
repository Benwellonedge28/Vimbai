# Duration-banded capital gains fixture

Pinned source: [rust/crates/calculations/tax/src/capital_gains.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/capital_gains.rs). Git blob `56d4d9d10161ffc913f2d9cad97a57e171a10941`.

**Observed at the pin.** capital_gains_tax floors losses at zero and applies its legacy 20 percent only above365 days, otherwise35 percent.

**Implementation and preservation contract.** Preserve pinned threshold and loss behavior, not current tax policy or eligibility proof.

**Acceptance and floor.** Positive gain100 at day365 yields35, day366 yields20; negative gain modeled zero.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

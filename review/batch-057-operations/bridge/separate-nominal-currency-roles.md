# Separate nominal currency roles

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-057-MULTI-CURRENCY-RECEIPTS-HANDOFF.md) · [Source trace](../../BATCH-057-SOURCE-TRACE.md).

**Scope and design owners:** [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) · [SECURITY-DESIGN.md](../../../rust/crates/domains/security/SECURITY-DESIGN.md)

**Typed input / prestate:** Invoice USD100, functional USD, EUR45 bank credit

**Decision / exact output:** Original amounts and role-specific identifiers

**Qualification and no-effect condition:** Reject implied conversion or grant by display currency

**Legacy compatibility:** Issued invoice and statement line remain unchanged

## Acceptance cases

### B057-bridge-separate-nominal-currency-roles-01: control

Run the typed contract and prove exact original, invoice and functional amounts separately.

### B057-bridge-separate-nominal-currency-roles-02: scope-mismatch

Change one of Book, customer, receipt account, currency pair or effective cut; do not join on same amount or reference alone.

### B057-bridge-separate-nominal-currency-roles-03: uncertified-input

Substitute estimated rate, identity fallback, draft allocation, provider acknowledgement or provisional journal for required owner proof.

### B057-bridge-separate-nominal-currency-roles-04: exactness-and-rounding

Exercise non-terminating ratio, off-by-one minor unit, or no-amount case; forbid hidden rounding, negative residual and fabricated source cash.

### B057-bridge-separate-nominal-currency-roles-05: retry-and-conflict

Replay identical operation and then altered digest under same scope; retain original result, no duplicate use of source value.

### B057-bridge-separate-nominal-currency-roles-06: concurrent-or-later-cut

Interleave two allocations or introduce late corrected rate or receipt; preserve frozen cuts and report missing or stale state.

### B057-bridge-separate-nominal-currency-roles-07: durability

Interrupt before durable effect and after possible commit but before reply; use original owner identity to distinguish outcomes.

### B057-bridge-separate-nominal-currency-roles-08: legacy

Observe prior response shape, reference, balances, fallback and status; keep compatibility separate from admission.

### B057-bridge-separate-nominal-currency-roles-09: negative-scope-of-effect

Independently confirm no unqualified exchange, refund, fees, revenue, posting, or paid state from valuation alone.

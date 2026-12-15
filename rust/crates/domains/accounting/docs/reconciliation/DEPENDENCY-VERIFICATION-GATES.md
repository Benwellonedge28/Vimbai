# Dependency verification gates

Design-stage gates; not executed tests.

| Gate | Required evidence | Failure disposition |
|---|---|---|
| D01 | Cargo dependency graph contains no consumer dependency | Block merge |
| D02 | Common types resolved against declared contracts | Record missing API; do not copy |
| D03 | Each Calculations dependency has unique-model admission evidence | Reject uncertified model |
| D04 | Posting intent reaches Ledger Core validation and adapter commit through established path | Block posting |
| D05 | Receipt binding and unknown outcome lookup verified | Keep unknown state |
| D06 | Legacy callers compile and regression fixtures pass | Preserve compatibility facade |
| D07 | New consumer fixture requires no accounting code change | Reject consumer-specific dispatch |
| D08 | Offline replay and concurrent retry preserve recognition identity | Block release |

No upstream Rust implementation inspection is authorized for Common or Calculations. No gate is marked passed merely because a design exists.

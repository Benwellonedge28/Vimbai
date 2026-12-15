# Migration evidence protocol

Status: proposed, not executed. Baseline 2d52888d0b9532e0b9586e251aad44dc9bfca575.

For every existing public operation, capture exact signature, caller locations, persistence effects, authorization assumptions, historical policy, valid input/output fixtures and known defects. Link the existing 44-file preservation matrix to the proposed target contract and test IDs. No removal until all callers and valid fixtures are accounted for.

## Parallel work packages

| Package | Evidence | Exit gate |
|---|---|---|
| M01 Source inventory | Full function bodies and public exports | Every existing operation mapped |
| M02 Caller inventory | Workspace call sites and external compatibility contracts | No unexplained caller |
| M03 Historical fixtures | Representative committed data, legacy rounding and error behavior | Historical results reproducible |
| M04 Defect correction | Approved semantic change, policy version and regression fixture | No silent historical mutation |
| M05 Dependency resolution | Common and Calculations declared contracts, ledger and platform interfaces | No copied upstream authority |
| M06 Cutover | Compatibility facade, staged activation and recovery evidence | No duplicate posting during transition |

Rollback may restore application routing, but must never roll back committed financial history. Unknown commit outcomes require authoritative lookup. Migration operations use stable identities and verified receipts. No migration may invent missing exchange rates, evidence or policy decisions. Retain original records and record explicit corrections through the authoritative ledger path.

All packages remain open. Common and Calculations Rust implementations are excluded from inspection. No repository writes are authorized by this document.

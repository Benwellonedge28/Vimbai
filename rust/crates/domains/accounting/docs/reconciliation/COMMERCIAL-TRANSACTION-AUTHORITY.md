# Commercial transaction authority reconciliation

Pinned repository commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. First 2500 characters of each design inspected; remaining text and API verification pending.

| Design path under domains/ | Blob | Operational authority | Accounting boundary |
|---|---|---|---|
| procurement/PROCUREMENT-DESIGN.md | `72354f314d1f3868d822fdb39b8610b76253056c` | Sourcing and commitments | Approved commitment, delivery conditions; no automatic liability |
| purchases/PURCHASES-DESIGN.md | `9245903a94f601e19ea06afa55f57912c470888b` | Acquisition transactions | Receipt, consideration, returns; determine asset or expense and obligation |
| sales/SALES-DESIGN.md | `74ba6a4acd3fe7024d9a8803604c26ff924281f1` | Commercial sales lifecycle | Fulfilment and consideration; recognise revenue only when criteria met |
| invoicing/INVOICING-DESIGN.md | `f516a1245f93995b30033d692ac985a61e496133` | Billing and discounts | Invoice revision, tax evidence, credit note; billing is not earned revenue |
| contracts/CONTRACTS-DESIGN.md | `e3373ecf2ee8197f649da1a71629d54793b2f3fe` | Contract lifecycle | Rights, obligations, amendments, performance evidence; apply accounting policy |

## Normative requirements
Use canonical Common economic event and contract references, not parallel schemas. Taxation supplies tax determinations; Accounting selects financial treatment. Preserve existing interfaces pending migration and parity. No consumer-specific dispatch, operational register or independent ledger. Missing upstream contracts are blockers.

## Acceptance
Verify order without delivery, partial fulfilment, advance payment, invoice before performance, credit note, return, contract modification, multi-currency settlement and duplicate observations. Compare resulting recognition against approved policy and durable ledger evidence. No executable verification performed.

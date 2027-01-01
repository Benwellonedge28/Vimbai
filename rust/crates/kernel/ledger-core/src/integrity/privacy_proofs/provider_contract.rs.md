# src/integrity/privacy_proofs/provider_contract.rs

## As built, 2027-01-01

What a proof provider must offer: its name, the version of its proof system and a way to check a proof against a statement's open part. No provider is approved, so the only provider here refuses every proof.

| Rule | Where it is tested |
| --- | --- |
| With no approved provider nothing is proven | `with_no_approved_provider_nothing_is_proven` in this file |

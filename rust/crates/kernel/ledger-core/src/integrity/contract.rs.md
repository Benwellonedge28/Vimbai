# src/integrity/contract.rs

## As built, 2027-01-01

What an integrity check may claim: a chain walk shows the entries given are linked and unchanged; a matched trusted checkpoint also shows nothing was removed up to it; nothing shows the entries after the last checkpoint are all there.

| Rule | Where it is tested |
| --- | --- |
| Completeness is claimed only up to a trusted checkpoint after a verified walk | `completeness_is_claimed_only_up_to_a_trusted_checkpoint_after_a_verified_walk` in this file |

# integrity/algorithm_reference.rs

## As built, 2027-01-01

The digest algorithm a commitment was made with. Only SHA-256 is known; any other name is refused, so a weaker algorithm can never be slipped in under a familiar-looking name.

| Rule | Where it is tested |
| --- | --- |
| Only sha 256 is known and a weaker name is refused | `only_sha_256_is_known_and_a_weaker_name_is_refused` in this file |

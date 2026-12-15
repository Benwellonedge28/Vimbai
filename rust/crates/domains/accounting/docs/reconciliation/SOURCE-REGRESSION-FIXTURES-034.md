# Regression specifications 034
Not executed. Each case requires authoritative fixtures and legacy comparison where applicable.

| ID | Input | Expected |
|---|---|---|
| TAX01 | Unknown scope | Reject rather than apply both |
| TAX02 | Malformed rate | Explicit invalid evidence |
| TAX03 | Historical rate revision | Original determination reproducible |
| TAX04 | Compound tax dependency cycle | Reject without posting |
| TAX05 | Three-decimal currency | Apply declared precision |
| TAX06 | Agency tax collected | Exclude from revenue when policy requires |
| LED01 | New unnamed consumer retries | Same durable receipt |
| LED02 | Same identity changed payload | Conflict |
| LED03 | Unknown normal side | Reject classification |
| LED04 | Contra revenue movement | Included with correct sign |
| LED05 | Unclosed current profit | Equity reconciles |
| LED06 | Legacy hash | Core verifies historical format |
| LED07 | Posted edit | Refuse; correction by reversal |
| LED08 | Commit response lost | Resolve authoritative outcome |
| JRN01 | Renamed chart account | Resolve by purpose |
| JRN02 | Purchase return | Reduce appropriate obligation and cost |
| JRN03 | Receipt against invoice | Reduce receivable without new revenue |
| JRN04 | Partial payment | Outstanding reflects allocation |
| JRN05 | Custom due date | Age from authoritative terms |
| JRN06 | Document commit interrupted | No false posted status |
| API01 | Existing public aliases | Compile and preserve supported behavior |
| API02 | New authorized consumer | No accounting code change for supported treatment |

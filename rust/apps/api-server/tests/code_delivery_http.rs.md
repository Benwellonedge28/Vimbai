# code_delivery_http.rs

## As built, 2026-12-27

One test, `a_code_goes_to_the_person_and_to_nobody_else`, walks a person through a factor by text message and a new password by email, with a small gateway
running inside the test. It is one test because the gateway is named by the settings of the process. The rules it holds are on
[identity.rs](../src/identity.rs.md).

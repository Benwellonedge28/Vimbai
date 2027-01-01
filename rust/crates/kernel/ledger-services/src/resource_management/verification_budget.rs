//! Mandatory checks get the budget first; one left without budget is not run, never assumed to pass.

pub fn allocate(
    mandatory: &[&str],
    optional: &[&str],
    budget: usize,
) -> (Vec<String>, Vec<String>) {
    let mut run = Vec::new();
    let mut not_run = Vec::new();
    for (at, check) in mandatory.iter().chain(optional.iter()).enumerate() {
        if at < budget {
            run.push((*check).to_owned());
        } else {
            not_run.push((*check).to_owned());
        }
    }
    (run, not_run)
}

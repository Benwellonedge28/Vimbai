//! Direct costs: a cost is attributed to a target only on documented consumption by it. An unsupported link goes to
//! unallocated.

pub fn attribute(target: &str, consumption_documented: bool) -> String {
    if consumption_documented {
        target.to_owned()
    } else {
        "unallocated".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_undocumented_link_is_unallocated() {
        assert_eq!(attribute("job-1", false), "unallocated");
        assert_eq!(attribute("job-1", true), "job-1");
    }
}

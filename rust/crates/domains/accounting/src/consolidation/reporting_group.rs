//! The reporting group: its identity, exact members, and the versioned ownership and control decision behind them.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub id: String,
    pub members: Vec<String>,
    pub decision_version: u32,
}

pub fn bind(id: &str, members: &[&str], decision_version: Option<u32>) -> Result<Group, String> {
    let decision_version = decision_version.ok_or("There is no ownership and control decision.")?;
    let mut sorted: Vec<String> = members.iter().map(|member| (*member).to_owned()).collect();
    sorted.sort();
    if sorted.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err("A member is listed twice.".into());
    }
    Ok(Group {
        id: id.into(),
        members: sorted,
        decision_version,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_needs_its_decision() {
        assert!(bind("g", &["a", "b"], Some(2)).is_ok());
        assert!(bind("g", &["a", "b"], None).is_err());
        assert!(bind("g", &["a", "a"], Some(2)).is_err());
    }
}

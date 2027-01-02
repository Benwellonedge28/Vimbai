//! Projects: an allocation is bound to the authoritative project id and its effective scope, never to a display name.

pub fn resolve<'a>(projects: &[(&'a str, &str, bool)], id: &str) -> Result<&'a str, String> {
    projects
        .iter()
        .find(|(held, _, active)| *held == id && *active)
        .map(|(held, _, _)| *held)
        .ok_or_else(|| format!("{id} is not an active project."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_names_do_not_resolve() {
        let projects = [("prj-7", "Borehole", true)];
        assert_eq!(resolve(&projects, "prj-7").unwrap(), "prj-7");
        assert!(resolve(&projects, "Borehole").is_err());
    }
}

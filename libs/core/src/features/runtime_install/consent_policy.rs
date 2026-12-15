use super::install_error::InstallError;
use super::install_plan_contract::InstallPlan;

/// What the user agreed to. Installing needs `agreed`. A licence that must be accepted also
/// needs its id in `accepted_licence`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Consent {
    /// The user agreed to the download that the plan describes.
    pub agreed: bool,
    /// The id of the licence that the user accepted, if any.
    pub accepted_licence: Option<String>,
}

/// Checks that the user agreed to what the plan says, before anything is fetched.
///
/// # Parameters
///
/// - `plan`: what the installation will do.
/// - `consent`: what the user agreed to.
///
/// # Errors
///
/// Returns [`InstallError::NotAgreed`] when the user did not agree, or did not accept a licence
/// that must be accepted.
pub fn check_consent(plan: &InstallPlan, consent: &Consent) -> Result<(), InstallError> {
    if !consent.agreed {
        return Err(InstallError::NotAgreed(format!(
            "installing {} {} downloads {} bytes from {} and needs the user's agreement",
            plan.title,
            plan.version,
            plan.size_bytes(),
            plan.source
        )));
    }
    if plan.licence.requires_acceptance
        && consent.accepted_licence.as_deref() != Some(plan.licence.id.as_str())
    {
        return Err(InstallError::NotAgreed(format!(
            "{} is under the licence {} ({}), which must be accepted first",
            plan.title, plan.licence.id, plan.licence.url
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::features::runtime_install::{plan_install, LicenceInfo};

    fn plan() -> InstallPlan {
        plan_install("kokoro", "windows-x86_64", Path::new("home")).unwrap()
    }

    #[test]
    fn nothing_is_fetched_without_the_user_agreeing() {
        let error = check_consent(&plan(), &Consent::default()).unwrap_err();
        assert!(error.to_string().contains("needs the user's agreement"));
        let agreed = Consent {
            agreed: true,
            ..Consent::default()
        };
        assert!(check_consent(&plan(), &agreed).is_ok());
    }

    #[test]
    fn a_licence_that_must_be_accepted_needs_its_id() {
        let mut plan = plan();
        plan.licence = LicenceInfo {
            id: "EULA-1".to_string(),
            url: "https://example.org/eula".to_string(),
            requires_acceptance: true,
        };
        let mut consent = Consent {
            agreed: true,
            accepted_licence: None,
        };
        assert!(check_consent(&plan, &consent)
            .unwrap_err()
            .to_string()
            .contains("must be accepted"));
        consent.accepted_licence = Some("MIT".to_string());
        assert!(check_consent(&plan, &consent).is_err());
        consent.accepted_licence = Some("EULA-1".to_string());
        assert!(check_consent(&plan, &consent).is_ok());
    }
}

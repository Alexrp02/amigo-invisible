use std::collections::{BTreeSet, HashSet};

pub const MIN_PLAYERS: usize = 2;
pub const MAX_PLAYERS: usize = 30;
pub const DEFAULT_PLAYERS: usize = 3;
pub const MAX_NAME_LENGTH: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormError {
    TooFewPlayers,
    TooManyPlayers,
    EmptyName,
    NameTooLong,
    DuplicateName,
    InvalidRestriction,
    UnknownRestriction,
    SelfRestriction,
}

impl FormError {
    pub fn message(self) -> &'static str {
        match self {
            Self::TooFewPlayers => "Hacen falta al menos 2 personas para hacer el sorteo.",
            Self::TooManyPlayers => "El sorteo admite como máximo 30 personas.",
            Self::EmptyName => "Escribe el nombre de todas las personas.",
            Self::NameTooLong => "Cada nombre puede tener como máximo 60 caracteres.",
            Self::DuplicateName => "Hay dos personas con el mismo nombre. Usad nombres distintos.",
            Self::InvalidRestriction => "Las restricciones del formulario no son válidas.",
            Self::UnknownRestriction => {
                "Hay una restricción con un nombre que no está en el sorteo."
            }
            Self::SelfRestriction => "Una persona no puede tener una restricción consigo misma.",
        }
    }
}

/// Player names that passed validation. Only `validate_names` can construct this type,
/// so the draw can rely on there being at least two clean, distinct names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedNames(Vec<String>);

impl ValidatedNames {
    pub fn as_slice(&self) -> &[String] {
        &self.0
    }
}

/// Symmetric forbidden pairs, stored as sorted player indices with the smaller
/// index first and deduplicated. Only `validate_restrictions` can construct this
/// type, so the draw can rely on every index being in range and on names having
/// matched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedRestrictions(Vec<(usize, usize)>);

impl ValidatedRestrictions {
    #[cfg(test)]
    pub fn empty() -> Self {
        Self(Vec::new())
    }

    pub fn as_slice(&self) -> &[(usize, usize)] {
        &self.0
    }
}

pub fn validate_names(raw_names: &[String]) -> Result<ValidatedNames, FormError> {
    if raw_names.len() < MIN_PLAYERS {
        return Err(FormError::TooFewPlayers);
    }
    if raw_names.len() > MAX_PLAYERS {
        return Err(FormError::TooManyPlayers);
    }

    let mut names = Vec::with_capacity(raw_names.len());
    let mut seen = HashSet::new();

    for raw_name in raw_names {
        let name = raw_name.trim();
        if name.is_empty() {
            return Err(FormError::EmptyName);
        }
        if name.chars().count() > MAX_NAME_LENGTH {
            return Err(FormError::NameTooLong);
        }
        if !seen.insert(name.to_lowercase()) {
            return Err(FormError::DuplicateName);
        }
        names.push(name.to_owned());
    }

    Ok(ValidatedNames(names))
}

/// Validates restriction fields shaped as a source index suffix and a target
/// name. A restriction is symmetric, so a restriction from A to B and its reverse
/// collapse into one pair.
pub fn validate_restrictions(
    names: &ValidatedNames,
    raw_restrictions: &[(String, String)],
) -> Result<ValidatedRestrictions, FormError> {
    let names = names.as_slice();
    let mut pairs = BTreeSet::new();

    for (raw_source, raw_target) in raw_restrictions {
        let source: usize = raw_source
            .parse()
            .map_err(|_| FormError::InvalidRestriction)?;
        if source >= names.len() {
            return Err(FormError::InvalidRestriction);
        }

        let target_name = raw_target.trim();
        let Some(target) = names.iter().position(|name| name == target_name) else {
            return Err(FormError::UnknownRestriction);
        };
        if source == target {
            return Err(FormError::SelfRestriction);
        }

        let pair = if source < target {
            (source, target)
        } else {
            (target, source)
        };
        pairs.insert(pair);
    }

    Ok(ValidatedRestrictions(pairs.into_iter().collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn trims_names_and_keeps_order() {
        let validated = validate_names(&raw(&["  Ana ", "Beto", " Carla"])).expect("valid names");
        assert_eq!(validated.as_slice(), &raw(&["Ana", "Beto", "Carla"]));
    }

    #[test]
    fn rejects_too_few_and_too_many_players() {
        assert_eq!(
            validate_names(&raw(&["Ana"])),
            Err(FormError::TooFewPlayers)
        );
        assert_eq!(validate_names(&[]), Err(FormError::TooFewPlayers));

        let too_many: Vec<String> = (0..=MAX_PLAYERS)
            .map(|index| format!("Persona {index}"))
            .collect();
        assert_eq!(validate_names(&too_many), Err(FormError::TooManyPlayers));
    }

    #[test]
    fn rejects_empty_names() {
        assert_eq!(
            validate_names(&raw(&["Ana", "   "])),
            Err(FormError::EmptyName)
        );
    }

    #[test]
    fn rejects_names_that_are_too_long() {
        let long_name = "a".repeat(MAX_NAME_LENGTH + 1);
        assert_eq!(
            validate_names(&raw(&["Ana", &long_name])),
            Err(FormError::NameTooLong)
        );
    }

    #[test]
    fn rejects_duplicate_names_ignoring_case() {
        assert_eq!(
            validate_names(&raw(&["Ana", "beto", "ANA"])),
            Err(FormError::DuplicateName)
        );
    }

    fn raw_restrictions(values: &[(&str, &str)]) -> Vec<(String, String)> {
        values
            .iter()
            .map(|(source, target)| ((*source).to_owned(), (*target).to_owned()))
            .collect()
    }

    #[test]
    fn validates_symmetric_restrictions_and_deduplicates() {
        let names = validate_names(&raw(&["Ana", "Beto", "Carla"])).expect("valid names");
        let restrictions = validate_restrictions(
            &names,
            &raw_restrictions(&[("0", " Beto "), ("1", "Ana"), ("2", "Ana")]),
        )
        .expect("valid restrictions");

        assert_eq!(restrictions.as_slice(), &[(0, 1), (0, 2)]);
    }

    #[test]
    fn rejects_unknown_restriction_names() {
        let names = validate_names(&raw(&["Ana", "Beto"])).expect("valid names");
        assert_eq!(
            validate_restrictions(&names, &raw_restrictions(&[("0", "Carla")])),
            Err(FormError::UnknownRestriction)
        );
    }

    #[test]
    fn rejects_self_restrictions() {
        let names = validate_names(&raw(&["Ana", "Beto"])).expect("valid names");
        assert_eq!(
            validate_restrictions(&names, &raw_restrictions(&[("0", "Ana")])),
            Err(FormError::SelfRestriction)
        );
    }

    #[test]
    fn rejects_malformed_or_out_of_range_restriction_sources() {
        let names = validate_names(&raw(&["Ana", "Beto"])).expect("valid names");
        assert_eq!(
            validate_restrictions(&names, &raw_restrictions(&[("x", "Beto")])),
            Err(FormError::InvalidRestriction)
        );
        assert_eq!(
            validate_restrictions(&names, &raw_restrictions(&[("2", "Beto")])),
            Err(FormError::InvalidRestriction)
        );
    }
}

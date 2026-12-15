use std::collections::HashSet;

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
}

impl FormError {
    pub fn message(self) -> &'static str {
        match self {
            Self::TooFewPlayers => "Hacen falta al menos 2 personas para hacer el sorteo.",
            Self::TooManyPlayers => "El sorteo admite como máximo 30 personas.",
            Self::EmptyName => "Escribe el nombre de todas las personas.",
            Self::NameTooLong => "Cada nombre puede tener como máximo 60 caracteres.",
            Self::DuplicateName => "Hay dos personas con el mismo nombre. Usad nombres distintos.",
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
        assert_eq!(validate_names(&raw(&["Ana"])), Err(FormError::TooFewPlayers));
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
}

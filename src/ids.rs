use std::fmt;

use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidId;

impl fmt::Display for InvalidId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("identificador no válido")
    }
}

impl std::error::Error for InvalidId {}

/// Identifier of a draw. It is always a random UUID and can only be built with
/// `generate` or by parsing a UUID string, so arbitrary strings never reach the
/// database or the templates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameId(Uuid);

impl GameId {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> Result<Self, InvalidId> {
        Uuid::parse_str(raw).map(Self).map_err(|_| InvalidId)
    }
}

impl fmt::Display for GameId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Secret token that identifies one player's assignment. Like `GameId`, it is
/// always a valid UUID and only built by generating or parsing one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AssignmentToken(Uuid);

impl AssignmentToken {
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(raw: &str) -> Result<Self, InvalidId> {
        Uuid::parse_str(raw).map(Self).map_err(|_| InvalidId)
    }
}

impl fmt::Display for AssignmentToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_rejects_arbitrary_strings() {
        assert!(GameId::parse("").is_err());
        assert!(GameId::parse("no-existe").is_err());
        assert!(GameId::parse("123").is_err());
        assert!(AssignmentToken::parse("").is_err());
        assert!(AssignmentToken::parse("no-existe").is_err());
    }

    #[test]
    fn generated_ids_are_unique_and_round_trip_through_parse() {
        let game_id = GameId::generate();
        let other_game_id = GameId::generate();
        assert_ne!(game_id, other_game_id);
        assert_eq!(GameId::parse(&game_id.to_string()), Ok(game_id));

        let token = AssignmentToken::generate();
        let other_token = AssignmentToken::generate();
        assert_ne!(token, other_token);
        assert_eq!(AssignmentToken::parse(&token.to_string()), Ok(token));
    }
}

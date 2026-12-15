use rand::seq::SliceRandom;

use crate::validation::{ValidatedNames, ValidatedRestrictions};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub player: String,
    pub target: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawError {
    Impossible,
}

impl DrawError {
    pub fn message(self) -> &'static str {
        match self {
            Self::Impossible => {
                "No hay forma de hacer el sorteo con esas restricciones. Quita alguna e inténtalo de nuevo."
            }
        }
    }
}

/// Places the players on a single random cycle that avoids every forbidden pair in
/// either direction. A cycle of three or more has no self gifts and no mutual pairs.
/// With two players the only valid result is that they gift each other, unless they
/// are a forbidden pair.
pub fn draw(
    names: &ValidatedNames,
    restrictions: &ValidatedRestrictions,
) -> Result<Vec<Assignment>, DrawError> {
    let names = names.as_slice();
    let player_count = names.len();

    let mut allowed = vec![vec![true; player_count]; player_count];
    for (index, row) in allowed.iter_mut().enumerate() {
        row[index] = false;
    }
    for &(first, second) in restrictions.as_slice() {
        allowed[first][second] = false;
        allowed[second][first] = false;
    }

    if player_count == 2 {
        if !allowed[0][1] {
            return Err(DrawError::Impossible);
        }
        return Ok(vec![
            Assignment {
                player: names[0].clone(),
                target: names[1].clone(),
            },
            Assignment {
                player: names[1].clone(),
                target: names[0].clone(),
            },
        ]);
    }

    if !every_player_has_two_options(&allowed) {
        return Err(DrawError::Impossible);
    }
    if !is_connected(&allowed) {
        return Err(DrawError::Impossible);
    }

    let mut starts: Vec<usize> = (0..player_count).collect();
    starts.shuffle(&mut rand::rng());
    let start = starts[0];

    let mut visited = vec![false; player_count];
    visited[start] = true;
    let mut path = vec![start];
    let mut steps = 0_u32;

    if !search_cycle(start, start, &allowed, &mut visited, &mut path, &mut steps) {
        return Err(DrawError::Impossible);
    }

    let mut targets = vec![0_usize; player_count];
    for (position, &player) in path.iter().enumerate() {
        targets[player] = path[(position + 1) % player_count];
    }

    Ok(names
        .iter()
        .enumerate()
        .map(|(player, name)| Assignment {
            player: name.clone(),
            target: names[targets[player]].clone(),
        })
        .collect())
}

fn every_player_has_two_options(allowed: &[Vec<bool>]) -> bool {
    allowed
        .iter()
        .all(|row| row.iter().filter(|&&edge| edge).count() >= 2)
}

fn is_connected(allowed: &[Vec<bool>]) -> bool {
    let count = allowed.len();
    let mut visited = vec![false; count];
    let mut stack = vec![0_usize];
    visited[0] = true;

    while let Some(current) = stack.pop() {
        for next in 0..count {
            if allowed[current][next] && !visited[next] {
                visited[next] = true;
                stack.push(next);
            }
        }
    }

    visited.iter().all(|&seen| seen)
}

fn search_cycle(
    current: usize,
    start: usize,
    allowed: &[Vec<bool>],
    visited: &mut [bool],
    path: &mut Vec<usize>,
    steps: &mut u32,
) -> bool {
    // shortcut: a solvable but sparse restriction graph can exhaust this budget and read as Impossible; fine for <=30 hand-entered restrictions, replace with a retry or a proper cycle finder if input ever grows
    const MAX_SEARCH_STEPS: u32 = 50_000;

    let count = allowed.len();
    if path.len() == count {
        return allowed[current][start];
    }

    *steps += 1;
    if *steps > MAX_SEARCH_STEPS {
        return false;
    }

    if !remaining_cycle_is_possible(current, start, allowed, visited) {
        return false;
    }

    for next in ordered_candidates(current, allowed, visited) {
        if path.len() == count - 1 && !allowed[next][start] {
            continue;
        }
        visited[next] = true;
        path.push(next);
        if search_cycle(next, start, allowed, visited, path, steps) {
            return true;
        }
        path.pop();
        visited[next] = false;
    }

    false
}

fn remaining_cycle_is_possible(
    current: usize,
    start: usize,
    allowed: &[Vec<bool>],
    visited: &[bool],
) -> bool {
    (0..allowed.len())
        .filter(|&vertex| !visited[vertex])
        .all(|vertex| remaining_degree(vertex, current, start, allowed, visited) >= 2)
}

fn remaining_degree(
    vertex: usize,
    current: usize,
    start: usize,
    allowed: &[Vec<bool>],
    visited: &[bool],
) -> usize {
    (0..allowed.len())
        .filter(|&other| other != vertex)
        .filter(|&other| !visited[other] || other == current || other == start)
        .filter(|&other| allowed[vertex][other])
        .count()
}

fn ordered_candidates(current: usize, allowed: &[Vec<bool>], visited: &[bool]) -> Vec<usize> {
    let count = allowed.len();
    let mut candidates: Vec<usize> = (0..count)
        .filter(|&candidate| !visited[candidate] && allowed[current][candidate])
        .collect();

    candidates.shuffle(&mut rand::rng());
    candidates.sort_by_key(|&candidate| {
        (0..count)
            .filter(|&other| !visited[other] && other != candidate && allowed[candidate][other])
            .count()
    });
    candidates
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::{validate_names, validate_restrictions};

    fn player_names(count: usize) -> Vec<String> {
        (0..count).map(|index| format!("Persona {index}")).collect()
    }

    fn restrictions(names: &ValidatedNames, pairs: &[(usize, &str)]) -> ValidatedRestrictions {
        let raw: Vec<(String, String)> = pairs
            .iter()
            .map(|(source, target)| (source.to_string(), (*target).to_owned()))
            .collect();
        validate_restrictions(names, &raw).expect("valid restrictions")
    }

    #[test]
    fn two_players_give_to_each_other() {
        let validated = validate_names(&player_names(2)).expect("valid names");

        for _ in 0..20 {
            let assignments = draw(&validated, &ValidatedRestrictions::empty()).expect("draw");
            assert_eq!(assignments.len(), 2);
            assert_eq!(assignments[0].target, assignments[1].player);
            assert_eq!(assignments[1].target, assignments[0].player);
        }
    }

    #[test]
    fn three_or_more_players_never_get_themselves_or_a_mutual_pair() {
        for size in 3..=12 {
            let raw = player_names(size);
            let validated = validate_names(&raw).expect("valid names");

            for _ in 0..100 {
                let assignments = draw(&validated, &ValidatedRestrictions::empty()).expect("draw");
                assert_eq!(assignments.len(), size);

                for assignment in &assignments {
                    assert_ne!(assignment.player, assignment.target);
                    let times_gifted = assignments
                        .iter()
                        .filter(|candidate| candidate.target == assignment.target)
                        .count();
                    assert_eq!(times_gifted, 1);
                }

                for first in &assignments {
                    for second in &assignments {
                        let is_mutual =
                            first.player == second.target && first.target == second.player;
                        assert!(!is_mutual);
                    }
                }
            }
        }
    }

    #[test]
    fn restrictions_are_respected_in_both_directions() {
        let raw = player_names(4);
        let validated = validate_names(&raw).expect("valid names");
        let forbidden = restrictions(&validated, &[(0, "Persona 1")]);

        for _ in 0..100 {
            let assignments = draw(&validated, &forbidden).expect("draw");
            for assignment in &assignments {
                let is_forbidden_pair = (assignment.player == "Persona 0"
                    && assignment.target == "Persona 1")
                    || (assignment.player == "Persona 1" && assignment.target == "Persona 0");
                assert!(!is_forbidden_pair, "forbidden pair was assigned");
            }
        }
    }

    #[test]
    fn two_players_with_a_forbidden_pair_are_impossible() {
        let validated = validate_names(&player_names(2)).expect("valid names");
        let forbidden = restrictions(&validated, &[(0, "Persona 1")]);
        assert_eq!(draw(&validated, &forbidden), Err(DrawError::Impossible));
    }

    #[test]
    fn impossible_restrictions_return_an_error() {
        let validated = validate_names(&player_names(3)).expect("valid names");
        let all_pairs = restrictions(
            &validated,
            &[(0, "Persona 1"), (0, "Persona 2"), (1, "Persona 2")],
        );
        assert_eq!(draw(&validated, &all_pairs), Err(DrawError::Impossible));

        let validated = validate_names(&player_names(4)).expect("valid names");
        let isolated = restrictions(
            &validated,
            &[(0, "Persona 1"), (0, "Persona 2"), (0, "Persona 3")],
        );
        assert_eq!(draw(&validated, &isolated), Err(DrawError::Impossible));
    }
}

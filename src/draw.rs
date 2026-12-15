use rand::seq::SliceRandom;

use crate::validation::ValidatedNames;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub player: String,
    pub target: String,
}

/// Places the players on a single random cycle: each player gifts the next one in the
/// shuffled order. A cycle of three or more has no self gifts and no mutual pairs.
/// With two players the only valid result is that they gift each other.
pub fn draw(names: &ValidatedNames) -> Vec<Assignment> {
    let names = names.as_slice();
    let mut order: Vec<usize> = (0..names.len()).collect();
    order.shuffle(&mut rand::rng());

    let mut targets = vec![0usize; names.len()];
    for (position, &player) in order.iter().enumerate() {
        targets[player] = order[(position + 1) % order.len()];
    }

    names
        .iter()
        .enumerate()
        .map(|(player, name)| Assignment {
            player: name.clone(),
            target: names[targets[player]].clone(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::validate_names;

    fn player_names(count: usize) -> Vec<String> {
        (0..count).map(|index| format!("Persona {index}")).collect()
    }

    #[test]
    fn two_players_give_to_each_other() {
        let validated = validate_names(&player_names(2)).expect("valid names");

        for _ in 0..20 {
            let assignments = draw(&validated);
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
                let assignments = draw(&validated);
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
}

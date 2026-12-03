use std::ops::RangeInclusive;
enum DivisionStatus {
    Battle,
    Peace,
}
struct Division {
    attack: f64,
    man_power: u64,
    health: f64,
    organization: f64,
    status: DivisionStatus,
}
fn main() {
    let mut bot_attacking = false;
    let mut player_attacking = false;
    let mut hours: i64 = 0;
    let mut day: i32 = 0;
    let base_attack: f64 = 5.0;
    let attack_hours = [6..=13, 15..=20];
    let attack_days = [1, 3, 6, 7, 8, 9, 12, 20, 23];
    let mut game_running = true;
    let mut division1 = Division {
        attack: 140.0,
        man_power: 1700,
        health: 80.0,
        organization: 70.0,
        status: DivisionStatus::Peace,
    };
    let mut division2 = Division {
        attack: 70.0,
        man_power: 1200,
        health: 100.0,
        organization: 80.0,
        status: DivisionStatus::Peace,
    };
    let max_organization1 = division1.organization;
    let max_organization2 = division2.organization;
    let max_health1 = division1.health;
    let max_health2 = division2.health;
    while game_running == true {
        calculate_battle(
            &base_attack,
            &mut division1,
            &mut division2,
            &mut bot_attacking,
            &mut player_attacking,
            &mut game_running,
            &max_organization1,
            &max_organization2,
            &max_health1,
            &max_health2,
        );
        std::thread::sleep(std::time::Duration::from_millis(100));
        calculate_time(
            &mut hours,
            &attack_hours,
            &mut bot_attacking,
            &mut player_attacking,
            &attack_days,
            &mut day,
        );
    }
    fn calculate_time(
        hours: &mut i64,
        attack_hours: &[RangeInclusive<i64>],
        bot_attacking: &mut bool,
        player_attacking: &mut bool,
        attack_days: &[i32],
        day: &mut i32,
    ) -> bool {
        if attack_hours.iter().any(|range| range.contains(hours)) && attack_days.contains(day) {
            *bot_attacking = true;
            *player_attacking = true;
        } else {
            *bot_attacking = false;
            *player_attacking = false;
        }

        *hours += 1;
        if *hours >= 24 {
            *hours = 0;
            *day += 1;
        }
        *bot_attacking
    }
}
fn calculate_battle(
    base_attack: &f64,
    division1: &mut Division,
    division2: &mut Division,
    bot_attacking: &mut bool,
    player_attacking: &mut bool,
    game_running: &mut bool,
    max_organization1: &f64,
    max_organization2: &f64,
    max_health1: &f64,
    max_health2: &f64,
) {
    let (attack1, attack2) = calculate_attack(base_attack, division1, division2);

    if *bot_attacking || *player_attacking {
        division1.status = DivisionStatus::Battle;
        division2.status = DivisionStatus::Battle;
        apply_damage(division1, attack2, *max_organization1, *max_health1);
        apply_damage(division2, attack1, *max_organization2, *max_health2);
    } else {
        division1.status = DivisionStatus::Peace;
        division2.status = DivisionStatus::Peace;

        recover_division(division1, *max_organization1, *max_health1);
        recover_division(division2, *max_organization2, *max_health2);
    }
    if *game_running && (*bot_attacking || *player_attacking) {
        println!(
            "Division 1 | HP: {} | ORG: {}",
            division1.health, division1.organization
        );

        println!(
            "Division 2 | HP: {} | ORG: {}",
            division2.health, division2.organization
        );
        println!("Attacking: {bot_attacking}");
    }
    if division1.health <= 0.0 || division2.health <= 0.0 {
        *game_running = false;
    }
}

fn calculate_attack(
    base_attack: &f64,
    division1: &mut Division,
    division2: &mut Division,
) -> (f64, f64) {
    let attack1: f64 = (division1.attack / 100.0) * base_attack;
    let attack2: f64 = (division2.attack / 100.0) * base_attack;

    (attack1, attack2)
}
fn apply_damage(division: &mut Division, attack: f64, max_organization: f64, max_health: f64) {
    if division.organization > 0.0 {
        division.organization = (division.organization - attack).clamp(0.0, max_organization);
    } else if division.organization <= 0.0 {
        division.health = (division.health - attack).clamp(0.0, max_health);
    }
}
fn recover_division(division: &mut Division, max_organization: f64, max_health: f64) {
    division.organization = (division.organization + 2.0).clamp(0.0, max_organization);
    division.health = (division.health + 0.5).clamp(0.0, max_health);
}

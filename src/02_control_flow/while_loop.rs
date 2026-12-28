fn rounds_to_reach_goal(mut savings: u32, goal: u32) -> u32 {
    let mut rounds = 0;
    while savings < goal {
        savings *= 2;
        rounds += 1;
    }
    rounds
}

fn main() {
    let mut fuel = 3;
    while fuel > 0 {
        println!("Fuel remaining: {}", fuel);

        fuel -= 1;
    }
    println!("Tank is empty.");

    let savings = 100;
    let goal = 1000;
    println!(
        "Doubling {} to reach {} takes {} rounds.",
        savings,
        goal,
        rounds_to_reach_goal(savings, goal)
    );
}

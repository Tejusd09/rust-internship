fn check_ride_access(height_cm: u32, has_ticket: bool) -> &'static str {
    if has_ticket {
        if height_cm >= 140 {
            "You may ride the roller coaster."
        } else {
            "You may ride the carousel instead."
        }
    } else {
        "Please buy a ticket first."
    }
}

fn main() {
    let visitors = [(160, true), (120, true), (170, false)];

    for (height_cm, has_ticket) in visitors {
        println!(
            "Height {} cm, ticket {}: {}",
            height_cm,
            has_ticket,
            check_ride_access(height_cm, has_ticket)
        );
    }

    let is_logged_in = true;
    let is_admin = false;

    if is_logged_in {
        if is_admin {
            println!("Opening the admin panel.");
        } else {
            println!("Opening the user panel.");
        }
    } else {
        println!("Please log in.");
    }
}

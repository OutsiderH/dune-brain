#[path = "build/card_like.rs"]
mod card_like;
#[path = "build/faction.rs"]
mod faction;
#[path = "build/location.rs"]
mod location;

fn main() {
    faction::generate_factions();
    location::generate_locations();
    card_like::generate_card_like();
}

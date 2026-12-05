#[path = "build/card_like.rs"]
mod card_like;
#[path = "build/location.rs"]
mod location;

fn main() {
    card_like::generate_card_like();
    location::generate_locations();
}

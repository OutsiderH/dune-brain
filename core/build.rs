#[path = "build/card_like.rs"]
mod card_like;
#[path = "build/location.rs"]
mod location;

fn main() {
    let locations = location::load_locations();
    location::generate_locations(&locations);
    card_like::generate_card_like(locations.into_iter().map(|location| location.source));
}

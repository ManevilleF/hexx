use super::{a_star, field_of_movement, range_fov};
use crate::Hex;
use std::collections::{HashMap, HashSet};

/// Uneven but fixed terrain costs, between 1 and 5
fn terrain(h: Hex) -> u32 {
    1 + (h.x * h.x * 7 + h.y * 13).rem_euclid(5) as u32
}

/// The tiles as a plain set: with `bevy_platform` the algorithms return another type
fn set(tiles: impl IntoIterator<Item = Hex>) -> HashSet<Hex> {
    tiles.into_iter().collect()
}

/// Cheapest cost from `start` to every reachable tile, by plain relaxation
fn cheapest(start: Hex, cost: impl Fn(Hex) -> Option<u32>) -> HashMap<Hex, u32> {
    let mut best = HashMap::from([(start, 0)]);
    let mut open = vec![start];
    while let Some(tile) = open.pop() {
        for next in tile.all_neighbors() {
            let Some(step) = cost(next) else { continue };
            let total = best[&tile] + step;
            if best.get(&next).is_none_or(|known| *known > total) {
                best.insert(next, total);
                open.push(next);
            }
        }
    }
    best
}

#[test]
fn a_star_finds_the_cheapest_path() {
    let cost = |h: Hex| (h.ulength() <= 5).then(|| terrain(h));
    let start = Hex::new(-4, 1);
    let best = cheapest(start, cost);
    for end in Hex::ZERO.range(5) {
        let path = a_star(start, end, |_, h| cost(h)).expect("every tile in range has a path");
        assert_eq!(path.first(), Some(&start));
        assert_eq!(path.last(), Some(&end));
        assert!(
            path.windows(2)
                .all(|w| w[0].unsigned_distance_to(w[1]) == 1)
        );
        let total: u32 = path.iter().skip(1).map(|h| terrain(*h)).sum();
        assert_eq!(total, best[&end], "from {start:?} to {end:?}");
    }
}

#[test]
fn a_star_without_a_route() {
    // The end is walled in by its six neighbors
    let end = Hex::new(2, 0);
    let cost = |_, h: Hex| (h.ulength() <= 5 && h.unsigned_distance_to(end) != 1).then_some(1);
    assert_eq!(a_star(Hex::new(-2, 0), end, cost), None);
}

#[test]
fn range_fov_in_the_open_is_the_full_range() {
    let fov = range_fov(Hex::ZERO, 4, |_| false);
    assert_eq!(set(fov), set(Hex::ZERO.range(4)));
}

#[test]
fn range_fov_stops_at_a_blocking_tile() {
    let wall = Hex::new(2, 0);
    let fov = range_fov(Hex::ZERO, 4, |h| h == wall);
    assert!(fov.contains(&Hex::new(1, 0)));
    for hidden in [wall, Hex::new(3, 0), Hex::new(4, 0)] {
        assert!(!fov.contains(&hidden), "{hidden:?} is behind the wall");
    }
}

#[test]
fn field_of_movement_adds_one_to_each_tile() {
    let free = field_of_movement(Hex::ZERO, 3, |_| Some(0));
    assert_eq!(set(free), set(Hex::ZERO.range(3)));
    let slow = field_of_movement(Hex::ZERO, 4, |_| Some(1));
    assert_eq!(set(slow), set(Hex::ZERO.range(2)));
}

#[test]
fn field_of_movement_goes_around_a_wall() {
    let wall = Hex::new(1, 0);
    let reach = field_of_movement(Hex::ZERO, 2, |h| (h != wall).then_some(0));
    assert!(!reach.contains(&wall));
    // Straight behind the wall: two steps through it, three around it
    assert!(!reach.contains(&Hex::new(2, 0)));
    let reach = field_of_movement(Hex::ZERO, 3, |h| (h != wall).then_some(0));
    assert!(reach.contains(&Hex::new(2, 0)));
}

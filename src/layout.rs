//! Where each clock goes along the Dock, and when to wake up next.

use crate::config::Position;

pub struct Item {
    pub position: Position,
    pub offset: i32,
    pub width: i32,
}

/// Returns the left edge of each clock, measured from the Dock's left edge.
///
/// Clocks that share a position sit side by side in the order they are listed. On the right the
/// first clock is the one nearest the edge. `offset` then nudges a single clock without moving
/// its neighbours.
pub fn layout(dock_width: i32, items: &[Item], margin: i32, gap: i32) -> Vec<i32> {
    let mut xs = vec![0; items.len()];

    let mut left = margin;
    let mut right = dock_width - margin;
    let center_total: i32 = items
        .iter()
        .filter(|i| i.position == Position::Center)
        .map(|i| i.width + gap)
        .sum::<i32>()
        - gap;
    let mut center = (dock_width - center_total.max(0)) / 2;

    for (x, item) in xs.iter_mut().zip(items) {
        let base = match item.position {
            Position::Left => {
                let at = left;
                left += item.width + gap;
                at
            }
            Position::Center => {
                let at = center;
                center += item.width + gap;
                at
            }
            Position::Right => {
                right -= item.width;
                let at = right;
                right -= gap;
                at
            }
        };
        *x = base + item.offset;
    }

    xs
}

/// Milliseconds until just after the next minute starts.
pub fn ms_until_next_minute(second: u32, millisecond: u32) -> u32 {
    let into = second.min(59) * 1000 + millisecond.min(999);
    60_000 - into + 20
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(position: Position, width: i32) -> Item {
        Item {
            position,
            offset: 0,
            width,
        }
    }

    #[test]
    fn right_clocks_stack_inward_from_the_edge() {
        let xs = layout(
            1000,
            &[item(Position::Right, 200), item(Position::Right, 100)],
            10,
            5,
        );
        assert_eq!(xs, vec![790, 685]);
    }

    #[test]
    fn left_clocks_stack_from_the_left() {
        let xs = layout(
            1000,
            &[item(Position::Left, 200), item(Position::Left, 100)],
            10,
            5,
        );
        assert_eq!(xs, vec![10, 215]);
    }

    #[test]
    fn center_group_is_centered_as_a_whole() {
        let xs = layout(
            1000,
            &[item(Position::Center, 200), item(Position::Center, 100)],
            10,
            20,
        );
        // 200 + 20 + 100 = 320 wide, so it starts at 340.
        assert_eq!(xs, vec![340, 560]);
    }

    #[test]
    fn offset_moves_one_clock_only() {
        let mut first = item(Position::Right, 200);
        first.offset = -50;
        let xs = layout(1000, &[first, item(Position::Right, 100)], 10, 5);
        assert_eq!(xs, vec![740, 685]);
    }

    #[test]
    fn mixed_positions_do_not_affect_each_other() {
        let xs = layout(
            1000,
            &[
                item(Position::Left, 100),
                item(Position::Right, 100),
                item(Position::Center, 100),
            ],
            0,
            0,
        );
        assert_eq!(xs, vec![0, 900, 450]);
    }

    #[test]
    fn wakes_just_after_the_minute() {
        assert_eq!(ms_until_next_minute(0, 0), 60_020);
        assert_eq!(ms_until_next_minute(59, 999), 21);
        assert_eq!(ms_until_next_minute(30, 500), 29_520);
    }
}

use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    let inst: Vec<usize> = input
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        })
        .collect();

    // Part 1
    let mut p1_distance = 0;

    let mut curr = 0;
    for &next in &inst {
        let dist = (next + 6 - curr) % 6;
        p1_distance += if dist == 0 { 6 } else { dist };
        curr = next;
    }

    println!("Part 1: {p1_distance}");

    // Part 2
    let mut p2_distance = 0;

    let mut freq = [0usize; 6];

    for &color in &inst {
        freq[color] += 1;
    }

    let mut curr = 0;

    for _ in 0..inst.len() {
        let mut best_color = 0;
        let mut max_dist = 0;

        for (color, &count) in freq.iter().enumerate() {
            if count == 0 {
                continue;
            }

            let dist = (color + 6 - curr) % 6;
            let dist = if dist == 0 { 6 } else { dist };

            if dist > max_dist {
                max_dist = dist;
                best_color = color;
            }
        }

        p2_distance += max_dist;
        curr = best_color;
        freq[best_color] -= 1;
    }

    println!("Part 2: {p2_distance}");
}

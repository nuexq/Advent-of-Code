use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    let ids: Vec<i32> = input
        .lines()
        .map(|line| line.parse::<i32>().unwrap())
        .collect();

    let mut hash: HashMap<i32, i32> = HashMap::new();

    for id in ids {
        *hash.entry(id).or_insert(0) += 1;
    }

    // Part 1
    let mut b_heap: Vec<(i32, i32)> = Vec::new();

    for (&id, &count) in &hash {
        let item = (id, count);

        if b_heap.len() < 3 {
            b_heap.push(item);
            continue;
        }

        let smallest = b_heap
            .iter()
            .enumerate()
            .min_by_key(|(_, item)| item.1)
            .unwrap()
            .0;

        if item.1 > b_heap[smallest].1 {
            b_heap[smallest] = item;
        }
    }

    let p1: i64 = b_heap.iter().map(|item| item.0 as i64).product();

    println!("Part 1: {p1}");

    // Part 2
    let mut s_heap: Vec<(i32, i32)> = Vec::new();

    for (&id, &count) in &hash {
        let item = (id, count);

        if s_heap.len() < 3 {
            s_heap.push(item);
            continue;
        }

        let biggest = s_heap
            .iter()
            .enumerate()
            .max_by_key(|(_, item)| item.1)
            .unwrap()
            .0;

        if item.1 < s_heap[biggest].1 {
            s_heap[biggest] = item;
        }
    }

    let p2: i64 = s_heap.iter().map(|item| item.0 as i64).product();

    println!("Part 2: {p2}");
}

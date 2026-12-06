use std::collections::HashMap;

use aoc::loadinput;

fn main() {
    let input = loadinput();
    let ids: Vec<u32> = input.lines().map(|l| l.parse::<u32>().unwrap()).collect();
    let mut map: HashMap<u32, u32> = HashMap::new();
    for id in ids {
        let entry = map.entry(id).or_default();
        *entry += 1;
    }
    let count = 3;
    let mut most_common = Vec::with_capacity(count);
    for _ in 0..count {
        // let (_, id) = map.iter().map(|(id, n)| (n, id)).max().unwrap();
        let (_, id) = map.iter().map(|(id, n)| (n, id)).min().unwrap();
        most_common.push(*id);
        map.remove(&id.clone());
    }
    let res = most_common.into_iter().fold(1, |acc, id| acc * id);
    println!("{}", res);
}

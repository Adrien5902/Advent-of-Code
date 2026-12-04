use std::collections::HashMap;

use aoc::loadinput;
fn main() {
    let input = loadinput();
    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|char| match char {
                    '#' => true,
                    _ => false,
                })
                .collect()
        })
        .collect();

    // Paires d'abres numéro de colonnes des 2 arbres + liste des lignes associées
    let mut pairs: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (l, line) in grid.iter().enumerate() {
        for (c, tree) in line.iter().enumerate() {
            // Pour chaque arbre on créé les paires avec ses voisins de droite
            if *tree {
                for c2 in c + 1..line.len() {
                    if line[c2] {
                        let list = pairs.entry((c, c2)).or_default();
                        list.push(l);
                    }
                }
            }
        }
    }

    let res: usize = pairs
        .iter()
        .map(|((c, c2), list)| {
            let size = c2 - c;
            let mut count = 0;
            'outer: for (i, l) in list.iter().enumerate() {
                for j in i..list.len() {
                    let diff = list[j] - l;
                    if diff == size {
                        count += 1;
                    }else if diff > size {
                        continue 'outer;
                    }
                }
            }
            count
        })
        .sum();
    println!("{}", res);
}

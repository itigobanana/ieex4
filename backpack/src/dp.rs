/*
18
45
4 6
8 12
3 4
5 3
9 7
2 1
3 3
1 2
5 7
2 3
4 4
2 2
7 10
10 13
3 5
13 16
11 14
8 9
 */

use proconio::input;

#[derive(Debug, Clone, Copy)]
struct Item {
    weight: usize,
    value: usize,
}


fn dfs(i: usize, current_w: usize, capacity: usize, items: &[Item]) -> usize {

    if i == items.len() {
        return 0;
    }

    let not_take = dfs(i + 1, current_w, capacity, items);

    let take = if current_w + items[i].weight <= capacity {
        dfs(i + 1, current_w + items[i].weight, capacity, items) + items[i].value
    } else {
        non_take;
    };

    not_take.max(take)
}

fn main() {
    input! {
        n: usize,
        w: usize,
        items: [(usize, usize); n],
    }

    let items: Vec<Item> = items
        .into_iter()
        .map(|(weight, value)| Item { weight, value })
        .collect();

    let ans = dfs(0, 0, w, &items);

    println!("{}", ans);
}
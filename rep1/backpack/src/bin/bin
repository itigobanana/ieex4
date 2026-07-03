use proconio::input;
use std::time::Instant;

fn dfs(
    i: usize,
    sum_capa: usize,
    capa: usize,
    items: &[(usize, usize)],
    memo: &mut Vec<Vec<Option<usize>>>,
) -> usize {
    if i == items.len() {
        return 0;
    }

    if let Some(res) = memo[i][sum_capa] {
        return res;
    }

    let not_take = dfs(i + 1, sum_capa, capa, items, memo);

    let take = if sum_capa + items[i].0 <= capa {
        dfs(i + 1, sum_capa + items[i].0, capa, items, memo) + items[i].1
    } else {
        not_take
    };

    let ans = not_take.max(take);

    memo[i][sum_capa] = Some(ans);

    ans
}

fn main() {
    input! {
        n: usize,
        capa: usize,
        items: [(usize, usize); n],
    }

    let mut memo = vec![vec![None; capa + 1]; n];

    let start = Instant::now();

    let max_price = dfs(0, 0, capa, &items, &mut memo);

    let duration = start.elapsed();

    println!("最大価格: {}", max_price);
    println!("実行時間: {:?} (約 {} ms)", duration, duration.as_millis());
}
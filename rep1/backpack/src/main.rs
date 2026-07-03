use proconio::input;
use std::time::Instant;

fn main() {
    input! {
        n: usize,
        capa: usize,
        items: [(usize, usize); n],
    }

    let start = Instant::now();

    let mut max_price = 0;

    for bit in 0..(1 << n) {
        let mut sum_price = 0;
        let mut sum_capa = 0;
        for i in 0..n {
            if (bit >> i) & 1 == 1 {
                sum_price += items[i].1;
                sum_capa += items[i].0;
            }
        }
        if sum_capa <= capa {
            if sum_price > max_price {
                max_price = sum_price;
            }
        }
    }

    let duration = start.elapsed();

    println!("最大価格: {}", max_price);
    // マイクロ秒(μs)とミリ秒(ms)で出力
    println!("実行時間: {:?} (約 {} ms)", duration, duration.as_millis());
}
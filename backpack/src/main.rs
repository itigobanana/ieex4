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

 //総当たりver
fn main(){
    
    input!{
        n: usize,
        capa: usize,
        items: [(usize, usize); n],
    }

    let mut max_price = 0;

    for bit in 0..(1 << n){
        let mut sum_price = 0;
        let mut sum_capa = 0;
        for i in 0..n{
            if (bit >> i) & 1 == 1{
                sum_price += items[i].1;
                sum_capa += items[i].0;
            }
        }
        if sum_capa <= capa{
            if sum_price > max_price{
                max_price = sum_price;
            }
        }
    }

    println!("{}", max_price);
}
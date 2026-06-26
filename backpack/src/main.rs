/*
18
45
4 8 3 5 9 2 3 1 5 2 4 2 7 10 3 13 11 8
6 12 4 3 7 1 3 2 7 3 4 2 10 13 5 16 14 9
 */

use proconio::input;

 //総当たりver
fn main(){
    
    input!{
        n: usize,
        capa: usize,
        capacity: [usize; n],
        price: [usize; n],
    }

    let mut max_price = 0;

    for bit in 0..(1 << n){
        let mut sum_price = 0;
        let mut sum_capa = 0;
        for i in 0..n{
            if (bit >> i) & 1 == 1{
                sum_price += price[i];
                sum_capa += capacity[i];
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
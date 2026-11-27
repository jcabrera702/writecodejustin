fn main() {
    let mut cart = Vec::new();
    cart.push("apple");
    cart.push("banana");
    cart.push("orange");

    
    print!("cart: ");
    for i in &cart{
        print!("{} ", i);
    }
    let last = cart.pop().unwrap_or("Cart is empty");
    println!();
    println!("last item removed: {}", last);
    println!("{cart:?}");
    //////////////////////////
    let scores: Vec<i32> = vec![10, 20, 30, 40, 50];
    let doubled_scores: Vec<i32> = scores.iter().map(|x| x * 2).collect();

    print!("scores: ");
    for score in &scores {
        print!("{} ", score);
    }
    println!();
    print!("doubled_scores: ");
    for i in &doubled_scores {
        print!("{} ", i);
    }
    println!();
}



use rand::Rng;

fn sum(a: u32, b: u32) -> u32 {
    a + b
}

fn size(s: &String) -> usize { s.len() }

fn main() {
    let x = 10; // Immutable 
    let mut y = 10; // Mutable
    println!("{}", y);
    y = 20;

    println!("x = {}", x);
    println!("y = {}", y);

    let age : u32 = 20; // Unsigned Integers (u8, u16, u32, u64, u128)
    let temp : i32 = -10; // Signed Integers (i8, i16, i32, i64, i128)
    let height : f64 = 1.76; // Floating-Point (f32 Single-precision and f64 Double-precision)
    let name : &str = "Matheus"; // String
    let yes_no : bool = true; // Boolean

    println!("{}, im learning Rust! im {} and im {}yo,  {}m tall, and the temperature here is {} Celcius", yes_no, name, age, height, temp);

    println!("{}", sum(10, 10));

    let num = 7;

    let odd_even = if num % 2 == 0 {
        "even"
    } else {
        "odd"
    }; // Dont forget to put a semicolon, all 'let' bindings need it
    println!("{}", odd_even);

    match num {
        0 => println!("zero"),
        1..=9 => println!("less than 10"), // '..=' = range
        _ => println!("greater than 9"), // underscore = else
    }

    // Ownership and Borrowing
    let bind1 = String::from("Ownership");
    let bind2 = bind1; // Changed the ownership
    // let mut bind1 = String::from("Ownership");
    // let bind2 = &mut bind1;
    println!("{}", bind2); // Error when try to print bind1

    let bind3 = &bind2; // Error when trying to borrow bind1 
    println!("size: {}", size(&bind3));

    let bind4 = bind3.clone(); 
    println!("{}, size: {}", bind3, size(&bind4));

    let n : u8 = rand::rng().random_range(1..=10);
    println!("random num: {}", n);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsigned_int_sum () {
        assert_eq!(sum(2, 3), 5, "Panik");
    }

    #[test]
    #[should_panic]
    fn unsigned_int_sum_panic () {
        assert_eq!(sum(2, 3), 4, "Panik");
    }
}

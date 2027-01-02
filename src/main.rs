fn main() {
    println!("Hello, world!");
    let chair1 = Chair{
        legs: 2,
        arms: 2,
        name: String::from("Chair 1")
    };

    println!("{:?}{:?}{:?}", chair1.legs, chair1.arms, chair1.name);
}

#[derive(Debug)]
struct Chair{
    legs: i32,
    arms: i32,
    name: String
}
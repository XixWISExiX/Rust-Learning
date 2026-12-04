use std::ops::Add;
use std::fmt;

pub fn run() {
    println!("traits");

    // Adds 2 Point objects together. This is by using the Add trait that has a type var.
    assert_eq!(
        Point { x: 1, y: 0 } + Point { x: 2, y: 3 },
        Point { x: 3, y: 3 }
    );
    println!("Point addition test passed");

    assert_eq!(
        Millimeters(800) + Meters(2),
        Millimeters(2_800)
    );
    println!("Millimeters + Meters addition test passed");

    // NOTE: Kind of like polymorphism
    let person = Human;
    Pilot::fly(&person);
    Wizard::fly(&person);
    person.fly();


    println!("A baby dog is called a {}", Dog::baby_name());
    // Calling the generic trait function
    println!("A baby dog is called a {}", <Dog as Animal>::baby_name());

    let point = Point { x: 6, y: 7 };
    point.outline_print();

    let v = vec![String::from("hello"), String::from("world")];
    println!("w = {}", Wrapper(v));
}

struct Counter {
    num: i32,
}

pub trait Iterator {
    type Item; // This is a generic term that the implementation needs to define.
    fn next(&mut self) -> Option<Self::Item>;
}

// NOTE: This is used because so we don't have to specify the generic every time.
impl Iterator for Counter {
    type Item = u32;
    fn next(&mut self) -> Option<Self::Item> {
        let num: u32 = 4;
        Some(num)
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
struct Point {
    x: i32, 
    y: i32, 
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

// NOTE: default generic
//trait Add<Rhs=Self> {
//    type Output;
//    fn add(self, rhs: Rhs) -> Self::Output;
//}

#[derive(Debug, Copy, Clone, PartialEq)]
struct Millimeters(u32);

#[derive(Debug, Copy, Clone, PartialEq)]
struct Meters(u32);

// NOTE: here Meters is RHS of the '+' operator.
impl Add<Meters> for Millimeters {
    type Output = Millimeters;

    fn add(self, other: Meters) -> Millimeters {
        Millimeters(self.0 + (other.0 * 1000))
    }
}

trait Pilot {
    fn fly(&self);
}

trait Wizard {
    fn fly(&self);
}

struct Human;

impl Pilot for Human {
    fn fly(&self) {
        println!("This is your captain speaking.");
    }
}

impl Wizard for Human {
    fn fly(&self) {
        println!("Up!");
    }
}

impl Human {
    fn fly(&self) {
        println!("*waving arms furiously*");
    }
}

trait Animal {
    fn baby_name() -> String;
}

struct Dog;

impl Dog {
    fn baby_name() -> String {
        String::from("Spot")
    }
}

impl Animal for Dog {
    fn baby_name() -> String {
        String::from("puppy")
    }
}



trait OutlinePrint: fmt::Display {
    fn outline_print(&self) {
        let output = self.to_string();
        let len = output.len();
        println!("{}", "*".repeat(len + 4));
        println!("*{}*", " ".repeat(len + 2));
        println!("* {output} *");
        println!("*{}*", " ".repeat(len + 2));
        println!("{}", "*".repeat(len + 4));
    }
}

// NOTE: Implementing Display for Point so we can Implement OutlinePrint for Point.
// (OutlinePrint requires Display)
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl OutlinePrint for Point {}



// NOTE: You can implement a custom wrapper struct to print out sub item (if you can't on it's own)
struct Wrapper(Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

// Safe, idiomatic Rust representation of 2D collision primitives and tests.

#[derive(Copy, Clone, Debug)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn sub(self, other: Vec2) -> Vec2 {
        Vec2 {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }

    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    // Clamp this vector component-wise to the inclusive range [lo, hi].
    pub fn clamp(self, lo: Vec2, hi: Vec2) -> Vec2 {
        Vec2 {
            x: self.x.max(lo.x).min(hi.x),
            y: self.y.max(lo.y).min(hi.y),
        }
    }

    // Component-wise max/min helpers (used by some utilities)
    pub fn max(self, other: Vec2) -> Vec2 {
        Vec2 {
            x: self.x.max(other.x),
            y: self.y.max(other.y),
        }
    }

    pub fn min(self, other: Vec2) -> Vec2 {
        Vec2 {
            x: self.x.min(other.x),
            y: self.y.min(other.y),
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct AABB {
    pub min: Vec2,
    pub max: Vec2,
}

#[derive(Copy, Clone, Debug)]
pub struct Circle {
    pub p: Vec2,
    pub r: f32,
}

// A public Shape enum to safely represent either primitive.
#[derive(Copy, Clone, Debug)]
pub enum Shape {
    Circle(Circle),
    AABB(AABB),
}

// Collision helpers (safe, idiomatic implementations)

fn circle_to_circle(a: &Circle, b: &Circle) -> bool {
    let delta = b.p.sub(a.p);
    let d2 = delta.dot(delta);
    let r = a.r + b.r;
    let r2 = r * r;
    d2 < r2
}

fn circle_to_aabb(circle: &Circle, aabb: &AABB) -> bool {
    let l = circle.p.clamp(aabb.min, aabb.max);
    let ab = circle.p.sub(l);
    let d2 = ab.dot(ab);
    let r2 = circle.r * circle.r;
    d2 < r2
}

fn aabb_to_aabb(a: &AABB, b: &AABB) -> bool {
    // No overlap if separated along any axis
    !(b.max.x < a.min.x || a.max.x < b.min.x || b.max.y < a.min.y || a.max.y < b.min.y)
}

// Public API: test collision between two shapes

pub fn collided(a: &Shape, b: &Shape) -> bool {
    match (a, b) {
        (Shape::Circle(A), Shape::Circle(B)) => circle_to_circle(A, B),
        (Shape::Circle(A), Shape::AABB(B)) => circle_to_aabb(A, B),
        (Shape::AABB(A), Shape::Circle(B)) => circle_to_aabb(B, A),
        (Shape::AABB(A), Shape::AABB(B)) => aabb_to_aabb(A, B),
        // If new shapes are added, this keeps the function exhaustive.
    }
}

// Added by me to test the function
fn main() {
    // Take two values from the command line
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 11 {
        eprintln!("Usage: {} <type_a> <type_b> <a_a> <a_b> <a_c> <a_d> <b_a> <b_b> <b_c> <b_d>", args[0]);
        std::process::exit(1);
    }

    let type_a: i32 = args[1].parse().unwrap();
    let type_b: i32 = args[2].parse().unwrap();
    let a_a: f32 = args[3].parse().unwrap();
    let a_b: f32 = args[4].parse().unwrap();
    let a_c: f32 = args[5].parse().unwrap();
    let a_d: f32 = args[6].parse().unwrap();
    let b_a: f32 = args[7].parse().unwrap();
    let b_b: f32 = args[8].parse().unwrap();
    let b_c: f32 = args[9].parse().unwrap();
    let b_d: f32 = args[10].parse().unwrap();

    let a = if type_a == 0 {
        Shape::Circle(Circle { p: Vec2::new(a_a, a_b), r: a_c })
    } else {
        Shape::AABB(AABB { min: Vec2::new(a_a, a_b), max: Vec2::new(a_c, a_d) })
    };

    let b =if type_b == 0 {
        Shape::Circle(Circle { p: Vec2::new(b_a, b_b), r: b_c })
    } else {
        Shape::AABB(AABB { min: Vec2::new(b_a, b_b), max: Vec2::new(b_c, b_d) })
    };

    println!("{}", collided(&a, &b));
}
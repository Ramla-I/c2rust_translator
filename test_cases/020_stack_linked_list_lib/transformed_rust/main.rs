#[derive(Debug)]
pub struct ListNode {
    pub value: i32,
    pub next: Option<Box<ListNode>>,
}

// Safe and idiomatic: returns None if the list is empty, otherwise the smallest value.
pub fn smallest_value(head: Option<&ListNode>) -> Option<i32> {
    head.map(|start| {
        let mut smallest = start.value;
        let mut current = start.next.as_deref();
        while let Some(node) = current {
            if node.value < smallest {
                smallest = node.value;
            }
            current = node.next.as_deref();
        }
        smallest
    })
}

// Added by me to test the function
fn main() {
    // Take two values from the command line
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <value1> <value2>", args[0]);
        std::process::exit(1);
    }
    let v1: i32 = match args[1].parse() {
        Ok(n) => n,
        Err(_) => {
            eprintln!("Error: value1 must be an integer!");
            std::process::exit(1);
        }
    };
    let v2: i32 = match args[2].parse() {
        Ok(n) => n,
        Err(_) => {
            eprintln!("Error: value2 must be an integer!");
            std::process::exit(1);
        }
    };
    let head = Some(Box::new(ListNode { value: v1, next: Some(Box::new(ListNode { value: v2, next: None })) }));
    let head = head.as_deref();
    println!("{:?}", smallest_value(head));
}
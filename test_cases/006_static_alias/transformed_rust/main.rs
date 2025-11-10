fn static_alias(outer: &mut i32, inner: &mut i32) -> i32 {
    if *outer >= *inner {
        *inner += *outer;
        *inner
    } else {
        *outer += *inner;
        *outer
    }
}

fn main() {
    // Collect command line arguments
    let mut args = std::env::args().collect::<Vec<String>>();
    if args.len() != 3 {
        eprintln!("Error: should only be two (integer) arguments!");
        std::process::exit(1);
    }

    // Parse first argument as initial value
    let initial_value: i32 = match args[1].parse() {
        Ok(n) => n,
        Err(_) => {
            eprintln!("Error: first argument must be an integer!");
            std::process::exit(1);
        }
    };

    // Parse second argument as number of iterations
    let iterations: i32 = match args[2].parse() {
        Ok(n) => n,
        Err(_) => {
            eprintln!("Error: second argument must be an integer!");
            std::process::exit(1);
        }
    };

    let mut running_sum = initial_value;
    let mut inner: i32 = 1;

    let mut i: i32 = 0;
    while i < iterations {
        // Update and obtain the next value
        running_sum = static_alias(&mut running_sum, &mut inner);
        println!("{}", running_sum);
        i += 1;
    }
}
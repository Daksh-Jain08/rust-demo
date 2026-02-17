use std::io;

fn take_input(str: &mut String) {
    str.clear();
    match io::stdin()
        .read_line(str) {
            Ok(_value) => {}
            Err(e) => {
                println!("Error reading input: {e}");
            }
        }
}

fn input_and_append(vec: &mut Vec<i32>) {
    let mut x = String::new();
    take_input(&mut x);
    let num: i32 = match x.trim().parse() {
        Ok(val) => val,
        Err(e) => {
            println!("Error while parsing: {e}");
            return;
        }
    };
    vec.push(num);
}

fn main() {
    let mut vec: Vec<i32> = Vec::new();
    let mut choice: String = String::new();

    loop {
        println!("Press 1 to add to vector.\nPress 2 to get a value.\nPress 3 to print vector.\nPress 4 to exit");
        println!("Enter your choice: ");
        take_input(&mut choice);
        let choice: i32 = match choice.trim().parse() {
            Ok(num ) => num,
            Err(_e) => {
                println!("Please enter a valid choice");
                continue;
            }
        };

        if choice == 1 {
            input_and_append(&mut vec);
        } else if choice == 2 {
            let mut input: String= String::new();
            take_input(&mut input);
            let mut idx: usize = input.trim().parse().expect("Enter a valid number");
            while idx > vec.len()-1 {
                println!("Enter a valid index, i.e, 0-{}", vec.len()-1);
                take_input(&mut input);
                idx = input.trim().parse().expect("Enter a valid number");
            }
            println!("The value at {idx} is {}.", vec[idx]);
        } else if choice == 3 {
            println!("{:?}", vec);
        } else if choice == 4 {
            return;
        } else {
            println!("Please enter a valid choice");
        }
    }
}
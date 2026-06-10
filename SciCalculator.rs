use std::io::{Write, stdout, stdin};


fn print_menu()
{   
    println!("\nCalculator Menu\n---------------\n0. Exit Program\n1. Addition\n2. Subtraction\n3. Multiplication\n4. Division\n5. Exponentiation\n6. Logarithm\n7. Display Average");
}

fn get_operand(previous_result: f32) -> f32
{
    // println!("TESTING: get operand called");
    
    let mut operand = String::new();
    
    stdin().read_line(&mut operand).expect("Line read failed (get_operand)");
    

    if operand.trim() == "RESULT" { // first -> RESULT
        return previous_result;
    }
    
    let final_operand: f32 = operand.trim().parse().expect("Not number (get_operand)");
    
    // println!("TESTING: final operand: {}", final_operand);
    return final_operand;
}

fn add(previous_result: f32) -> f32
{
    // println!("TESTING: add called");
    
    print!("Enter first operand: ");
    stdout().flush().unwrap();
    let x = get_operand(previous_result);
    
    print!("Enter second operand: ");
    stdout().flush().unwrap();
    let y = get_operand(previous_result);
    
    // println!("TESTING: x: {}, y: {}", x, y);

    return x + y;
}


fn subtract(previous_result: f32) -> f32 
{
    // println!("TESTING: subtract called");
    
    print!("Enter first operand: ");
    stdout().flush().unwrap();
    let x = get_operand(previous_result);
    
    print!("Enter second operand: ");
    stdout().flush().unwrap();
    let y = get_operand(previous_result);
    
    // println!("TESTING: x: {}, y: {}", x, y);

    return x - y;
}

fn multiply(previous_result: f32) -> f32
{
    // println!("TESTING: multiply called");
    
    print!("Enter first operand: ");
    stdout().flush().unwrap();
    let x = get_operand(previous_result);
    
    print!("Enter second operand: ");
    stdout().flush().unwrap();
    let y = get_operand(previous_result);
    
    // println!("TESTING: x: {}, y: {}", x, y);

    return x * y;
}

fn divide(previous_result: f32) -> f32
{
    // println!("TESTING: division called");
    
    print!("Enter first operand: ");
    stdout().flush().unwrap();
    let x = get_operand(previous_result);
    
    print!("Enter second operand: ");
    stdout().flush().unwrap();
    let y = get_operand(previous_result);
    
    // println!("TESTING: x: {}, y: {}", x, y);

    return x / y;
}

fn exponent(previous_result: f32) -> f32
{
    // println!("TESTING: exponent called");
    
    print!("Enter first operand: ");
    stdout().flush().unwrap();
    let x = get_operand(previous_result);
    
    print!("Enter second operand: ");
    stdout().flush().unwrap();
    let y = get_operand(previous_result);
    
    // println!("TESTING: x: {}, y: {}", x, y);

    return f32::powf(x, y);
}

fn log(previous_result: f32) -> f32
{
    // println!("TESTING: exponent called");
    
    print!("Enter first operand: ");
    stdout().flush().unwrap();
    let x = get_operand(previous_result);
    
    print!("Enter second operand: ");
    stdout().flush().unwrap();
    let y = get_operand(previous_result);
    
    // println!("TESTING: x: {}, y: {}", x, y);

    return y.log(x);
}

fn all_results(sum_calculations: f32, total_calculations: i32) -> bool
{
    if total_calculations == 0 {
        println!("\nError: No calculations yet to average!");
        return false;
    }
    
    println!("\nSum of calculations: {}", sum_calculations);
    println!("Number of calculations: {}", total_calculations);

    let total_calculations_casted: f32 = total_calculations as f32;

    let average_calcs = sum_calculations / total_calculations_casted;

    println!("Average of calculations: {:.2}", average_calcs);

    return false;
}


fn main() 
{
    let mut menu_choice = String::new(); 
    let mut menu_choice_casted: i32 = 0;   
    
    let mut previous_result = 0.0;
    let mut sum_calculations = 0.0;
    let mut total_calculations: i32 = 0;
    
    let mut print_da_menu: bool = true;

    loop {
        sum_calculations += previous_result;
        
        if print_da_menu == true {
            println!("\nCurrent Result: {}", previous_result);
            print_menu();
        }

        print!("\nEnter Menu Selection: "); 
        stdout().flush().unwrap();
        menu_choice.clear();
        stdin().read_line(&mut menu_choice).expect("Read line failed");
        let menu_choice_casted: i32 = menu_choice.trim().parse().expect("Not number");

        if menu_choice_casted == 0 {
            break;
        }
        else if menu_choice_casted == 1 {
            print_da_menu = true;
            previous_result = add(previous_result);
            total_calculations += 1;
        } 
        else if menu_choice_casted == 2 {
            print_da_menu = true;
            previous_result = subtract(previous_result);
            total_calculations += 1;
        }
        else if menu_choice_casted == 3 {
            print_da_menu = true;
            previous_result = multiply(previous_result);
            total_calculations += 1;
        }
        else if menu_choice_casted == 4 {
            print_da_menu = true;
            previous_result = divide(previous_result);
            total_calculations += 1;
        }
        else if menu_choice_casted == 5 {
            print_da_menu = true;
            previous_result = exponent(previous_result);
            total_calculations += 1;
        }
        else if menu_choice_casted == 6 {
            print_da_menu = true;
            previous_result = log(previous_result);
            total_calculations += 1;
        }
        else if menu_choice_casted == 7 {
            print_da_menu = all_results(sum_calculations, total_calculations);
        }
        else { 
            println!("\nError: Invalid selection!"); 
            print_da_menu = false;
        }
    
    }
    
    println!("\nThanks for using this calculator. Goodbye!");
}
    

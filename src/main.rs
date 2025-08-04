use std::io;
use rand::Rng;

fn main() {
    println!("Dice Rolling Simulator");
    println!("Commands:");
    println!(" roll <sides> <count> - ROll dice (e.g., 'roll 6 2' for 2 six-sided dice)");
    println!("roll <sides> - Roll one die (e.g., 'roll 20' for a d20)");
    println!(" stats - Show rolling statistics");
    println!(" quit- Exit the program\n");
    
    let mut total_rolls = 0;
    let mut total_sum = 0;
    
    loop{
		println!("Enter command:");
		
		let mut input = String::new();
		io::stdin()
			.read_line(&mut input)
			.expect("Failed to read line");
			
		let input = input.trim();
		
		if input.to_lowercase() == "quit" {
			println!("Thanks for rolling!");
			break;
		
		}
		
		if input.to_lowercase() == "stats" {
			show_stats(total_rolls, total_sum);
			continue;
		}
		
		match parse_and_roll(input) {
			Ok((results, sum)) => {
				display_results(&results, sum);
				total_rolls += results.len();
				total_sum += sum;
				total_sum += sum;
			},
			Err(err) => println!("Error: {}\n", err),
		}
	}
}

fn parse_and_roll(input: &str) -> Result<(Vec<u32>, u32), String> {
		let parts: Vec<&str> = input.split_whitespace().collect();
		
		if parts.len() < 2 || parts[0].to_lowercase() !="roll" {
			return Err("Use format: 'roll <sides>' or 'roll <sides> <count>'".to_string());
		}
		
		let sides = parts[1].parse::<u32>()
			.map_err(|_| format!("'{}' is not a valid number of sides", parts[1]))?;
			
		if sides < 2 {
			return Err("Dice must have at least 2 sides".to_string());
		}
		
		let count = if parts.len() >= 3 {
			parts[2].parse::<u32>()
				.map_err(|_| format!("'{}' is not a valid count", parts[2]))?
			}else{
				1
			};
			
			if count == 0 {
				return Err("Must roll at least 1 die".to_string());
			}
			
			if count > 100 {
				return Err("Cannot roll more than 100 dice at once".to_string());
			}
			
			let results = roll_dice(sides, count);
			let sum = results.iter().sum();
			
			Ok((results, sum))
		}
		
		fn roll_dice(sides: u32, count: u32) -> Vec<u32> {
			let mut rng = rand::thread_rng();
			(0..count)
				.map(|_| rng.gen_range(1..=sides))
				.collect()
			}
			
		fn display_results(results: &[u32], sum: u32){
			if results.len() == 1 {
				println!("Rolled: {}\n", results[0]);
			}else{
				println!("Rolled {} dice:", results.len());
				println!("Results: {:?}", results);
				println!("Total: {}\n", sum);
			}
		}
		
		fn show_stats(total_rolls: usize, total_sum: u32){
			if total_rolls == 0 {
				println!("No dice rolled yet!\n");
			}else{
				let average = total_sum as f64 / total_rolls as f64;
				println!("Rolling Statistics: ");
				println!("TOtal dice rolled:{}", total_rolls);
				println!("Total sum: {}", total_sum);
				println!("Average roll: {:.2}\n", average);
			}
		}
		

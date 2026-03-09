/*
By: <Mateo Machado>
Date: 2026-03-09
Program Details: <This changes Farenheit to Celcius>
*/
fn main() {
use std::io;
let mut farenheit = String::new();
println!("Enter a number in farenheit:");
io::stdin().read_line(&mut farenheit).expect("Failed to read line");
let _num: f32 = farenheit.trim().parse().expect("temp");
let num = farenheit.trim().parse::<f32>();
if let Ok(num) = num {
println!("Farenheit: {:.2}", num);
println!("Celcius: {:.2}", (num - 32 as f32) / 1.8);
}else {println!("Don't be stupid");}}


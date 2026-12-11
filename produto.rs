use std::io;

fn main() {
   
    let mut valor = String::new();
    let ler = io::stdin();
    let mut n:i32;
    ler.read_line(&mut valor).expect("");
    n = valor.trim().parse().expect("");
    valor.clear();
    ler.read_line(&mut valor).expect("");
    n = n * valor.trim().parse::<i32>().expect("");
    
    println!("PROD = {}",n);
    
}
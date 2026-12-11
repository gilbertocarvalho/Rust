use std::io;

fn main() {
   
    let mut valor = String::new();
    let ler = io::stdin();
    let mut n:i32;
    let mut n1:i32;
    ler.read_line(&mut valor).expect("");
    n = valor.trim().parse::<i32>().expect("");
    valor.clear();
    ler.read_line(&mut valor).expect("");
    n = n * valor.trim().parse::<i32>().expect("");
    valor.clear();
    ler.read_line(&mut valor).expect("");
    n1 = valor.trim().parse::<i32>().expect("");
    valor.clear();
    ler.read_line(&mut valor).expect("");
    n1 = n1 *valor.trim().parse::<i32>().expect("");
    println!("DIFERENCA = {}",n-n1);
}

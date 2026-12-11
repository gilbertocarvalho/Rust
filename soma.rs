use std::io;

fn main()
{
    let mut valor = String::new();
    let ler = io::stdin();
    let mut n:i32;
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    n = valor.trim().parse().expect("erro: valor não é int");
    valor.clear();
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    n  = n + valor.trim().parse::<i32>().expect("erro: valor não é int");


    println!("X = {}",n);
}

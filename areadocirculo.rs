use std::io;

fn main()
{
    let mut valor = String::new();
    let ler = io::stdin();
    let  n:f64;
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    n = valor.trim().parse().expect("erro: valor não é float");



    println!("A={:.4}",n*n*3.14159);
}

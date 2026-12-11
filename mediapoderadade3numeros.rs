use std::io;

fn main()
{
    let mut valor = String::new();
    let ler = io::stdin();
    let mut n:f64;
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    n = valor.trim().parse::<f64>().expect("erro: valor não é double")*2.0;
    valor.clear();
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    n  = n + valor.trim().parse::<f64>().expect("erro: valor não é double")*3.0;
    valor.clear();
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    n  = n + valor.trim().parse::<f64>().expect("erro: valor não é double")*5.0;
    

    println!("MEDIA = {:.1}",n/10.0);
}

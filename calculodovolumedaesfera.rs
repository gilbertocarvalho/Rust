use std::io;

fn main()
{
    let mut valor = String::new();
    let ler = io::stdin();
    let   raio:f64;
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    raio  = valor.trim().parse::<f64>().expect("erro: valor não é int");
    
    


    println!("VOLUME = {:.3}",raio*raio*raio*3.14159*(4.0/3.0));

}

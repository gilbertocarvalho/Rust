use std::io;

fn main()
{
    let mut valor = String::new();
    let ler = io::stdin();
    let  mut numerodeitens:i32;
    let  mut valoritem:f32;
    let  subtotal:f32;
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    numerodeitens  = valor.split(" ").collect::<Vec<_>>()[1].trim().parse::<i32>().expect("erro: valor não é int");
    valoritem  = valor.split(" ").collect::<Vec<_>>()[2].trim().parse::<f32>().expect("erro: valor não é float");
    subtotal = (numerodeitens as f32)*valoritem;
    valor.clear();
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    numerodeitens  = valor.split(" ").collect::<Vec<_>>()[1].trim().parse::<i32>().expect("erro: valor não é int");
    valoritem  = valor.split(" ").collect::<Vec<_>>()[2].trim().parse::<f32>().expect("erro: valor não é float");

    


    println!("VALOR A PAGAR : R$ {:.2}",subtotal + ((numerodeitens as f32)*valoritem));

}

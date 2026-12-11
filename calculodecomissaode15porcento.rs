use std::io;

fn main()
{
    let mut valor = String::new();
    let ler = io::stdin();
    let  salario:f64;
    let  totalvendido:f64;
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    valor.clear();
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    salario  = valor.trim().parse::<f64>().expect("erro: valor não é int");
    valor.clear();
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    totalvendido =  valor.trim().parse::<f64>().expect("erro: valor não é float");
    


    println!("TOTAL = R$ {:.2}",salario+(totalvendido*0.15));

}

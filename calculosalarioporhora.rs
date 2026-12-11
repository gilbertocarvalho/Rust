use std::io;

fn main()
{
    let mut valor = String::new();
    let ler = io::stdin();
    let n:i32;
    let horastrabalhadas:i32;
    let  salarioporhora:f32;
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    n = valor.trim().parse::<i32>().expect("erro: valor não é int");
    valor.clear();
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    horastrabalhadas  = valor.trim().parse::<i32>().expect("erro: valor não é int");
    valor.clear();
    ler.read_line(&mut valor).expect("erro: valor não pode ser lido");
    salarioporhora  =  valor.trim().parse::<f32>().expect("erro: valor não é float");
    

    println!("NUMBER = {}",n);
    println!("SALARY = U$ {:.2}",(horastrabalhadas as f32)*salarioporhora);

}

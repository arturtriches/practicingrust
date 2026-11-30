//so muda quando tem o mut (que eh de muttable!!!) pra reatribuir variavel
//se voce redeclara com o let nao precisa do mut (shadowing eh o nome disso)
fn main() {
    let mut x = 5;
    println!("valor {x}");
    x = 6;
    println!("valor {x}");

    let y = 3;
    let y = y + 1;

    { //inner scope (sim pode fazer isso)
        let y = y + 2;
        println!("y = {y}");
    }

    println!("y = {y}");

//int tem i4,8,16,32,64 e também u (signed e unsigned)
//float é ieee754 32 e 64 bits (padrao 32)
//char é  com aspas simples, unicode vem por padrao
//string é com aspas duplas
//pode ter anotacao explicita de tipo ou nao depende

    let x:(i32,f64,char) = (12, 3.45, 'a'); //tupla pode ter tipo diferente por casa e NAO aumenta e diminui de tamanho é estatico
    println!("2o valor: {}",x.1); //dentro da chave eh so pra string (char nao conta voce testou)

//array tem tamanho fixo e so pode ser de um tipo
//sintaxe:

    let a1 = [1,2,3,4,5];
    let a2: [i32;5];
    let a3 = [0; 5];

    let 1_elem = a1[0];
//em a2 declara e os : dao propriedade (tipo e tamanho ali)
//bom pra informacoes que voce sabe a quantidade de
//a3 declara 0 nas 5 posicoes que tem (mais top assim)
//acesso por index eh começando no 0
}

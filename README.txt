low-level-chess-rust

       Um prototipo de xadrez focado em fundamentos da computação, 
manipulação direta de buffer de pixels(Frame Buffer), game loop raiz 
em Rust xD. A ideia é fazer oq puder na mão , pra visualizar bem o flu -
xo, sem abstrações inuteis que impedem o entendimento real.
      A matematica aplicada aqui : formula de linearização de matriz : 
Indice = (Y x Largura) + X.
      Rust vs C : era pra usar C, mas não to no meu pc, nao pode rodar
gcc aqui nessa maquina, pelo menos evitamos Buffer Overflow que
em C seria facil acontecer se errar e desenhar fora da tela. 
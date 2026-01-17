use minifb::{Key, Window, WindowOptions};

const WIDTH: usize = 640;
const HEIGHT: usize = 640;

// 1. O MOLDE (Struct)
struct Peca {
    x: usize, // Posição na grade (0-7)
    y: usize, // Posição na grade (0-7)
    cor: u32,
}

// 2. A FERRAMENTA DE PINTURA (Função de Rasterização)
// Em C seria: void desenhar_circulo(uint32_t *buffer, int cx, int cy, int raio, uint32_t cor)
fn desenhar_circulo(buffer: &mut Vec<u32>, cx: usize, cy: usize, raio: usize, cor: u32) {
    let raio_quadrado = (raio * raio) as isize;

    for y in (cy.saturating_sub(raio))..(cy + raio).min(HEIGHT) {
        for x in (cx.saturating_sub(raio))..(cx + raio).min(WIDTH) {
            // Matemática de Pitágoras: a^2 + b^2 < r^2
            let dx = x as isize - cx as isize;
            let dy = y as isize - cy as isize;

            if dx * dx + dy * dy < raio_quadrado {
                let index = y * WIDTH + x;
                buffer[index] = cor;
            }
        }
    }
}

fn main() {
    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];
    
    // Nossos dados (Estado inicial)
    let mut peoes = vec![
        Peca { x: 0, y: 6, cor: 0x00FF0000 }, // Peão Vermelho
        Peca { x: 4, y: 1, cor: 0x0000FF00 }, // Peão Verde
    ];

    let mut window = Window::new(
        "Xadrez de Baixo Nível - Kevin",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    )
    .unwrap_or_else(|e| {
        panic!("{}", e);
    });

    window.limit_update_rate(Some(std::time::Duration::from_micros(16600)));

    while window.is_open() && !window.is_key_down(Key::Escape) {
        
        // --- LOGICA DE MOVIMENTO (INPUT POLLING) ---
        // Aqui a gente altera os DADOS antes de desenhar
        if window.is_key_pressed(Key::Right, minifb::KeyRepeat::No) {
            peoes[0].x = (peoes[0].x + 1) % 8;
        }
        if window.is_key_pressed(Key::Left, minifb::KeyRepeat::No) {
            if peoes[0].x > 0 { peoes[0].x -= 1; }
        }

        // --- CAMADA 1: DESENHAR O TABULEIRO ---
        let tile_size = WIDTH / 8;
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let grid_x = x / tile_size;
                let grid_y = y / tile_size;

                let color = if (grid_x + grid_y) % 2 == 0 {
                    0x00eeeeee 
                } else {
                    0x00333333 
                };
                buffer[y * WIDTH + x] = color;
            }
        }

        // --- CAMADA 2: DESENHAR AS PEÇAS ---
        for peao in &peoes {
            // Convertendo a posição da grade (0-7) para pixels da tela
            let centro_x = peao.x * tile_size + (tile_size / 2);
            let centro_y = peao.y * tile_size + (tile_size / 2);
            let raio = 30;

            desenhar_circulo(&mut buffer, centro_x, centro_y, raio, peao.cor);
        }

        // --- CAMADA 3: PLOTAR NA TELA ---
        window
            .update_with_buffer(&buffer, WIDTH, HEIGHT)
            .expect("Erro ao atualizar buffer");
    }
}
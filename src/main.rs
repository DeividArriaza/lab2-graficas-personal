use minifb::{Key, Window, WindowOptions};
use std::time::Duration;

mod cowboys_life;
mod framebuffer;
mod patrones;

use crate::cowboys_life::vive_o_muere;
use crate::cowboys_life::bool_a_color;
use crate::framebuffer::Framebuffer;

// Píxeles de ventana por célula.
const ESCALA: usize = 5;

fn main() {
    let framebuffer_width = 200;
    let framebuffer_height = 144;
    // Derivada del tablero: ScaleMode::Stretch escala cada eje por separado y
    // deformaría las células si las proporciones no coincidieran.
    let window_width = framebuffer_width * ESCALA;
    let window_height = framebuffer_height * ESCALA;

    let mut framebuffer = Framebuffer::new(framebuffer_width, framebuffer_height);

    let mut window = Window::new(
        "Lab2-Conway's Game of Life",
        window_width,
        window_height,
        WindowOptions::default(),
    )
    .unwrap();

    framebuffer.set_background_color(0x000000);
    framebuffer.set_current_color(0xFFFFFF);
    // 200 y 144 son múltiplos de 8, así que la armada calza exacta al dar la
    // vuelta. Sin toroide las naves se estrellan contra el borde.
    framebuffer.set_wrap(true);

    // Inicio de la vida. Escenario activo:
    patrones::lluvia_de_canones(&mut framebuffer);

    // Escenarios alternativos que también cubren el tablero completo:
    // patrones::tormenta(&mut framebuffer, 8, 7);
    // patrones::guerra_de_canones(&mut framebuffer, 7);
    // patrones::armada(&mut framebuffer, 8);
    // patrones::rickroll(&mut framebuffer);
    // patrones::sopa_simetrica(&mut framebuffer, 35, 12345);
    // patrones::sopa(&mut framebuffer, 35, 999);
    // patrones::mosaico_pulsares(&mut framebuffer);
    // patrones::lluvia_de_canones(&mut framebuffer);

    // Patrones locales:
    // patrones::gosper_glider_gun(&mut framebuffer, 3, 3);
    // patrones::glider(&mut framebuffer, 10, 10);
    // patrones::lwss(&mut framebuffer, 10, 40);
    // patrones::r_pentomino(&mut framebuffer, 64, 48);
    // patrones::acorn(&mut framebuffer, 60, 48);

    // ~12 generaciones por segundo.
    let frame_delay = Duration::from_millis(80);

    //Vector donde se almacenarán todos los pixeles con sus nuevos estados
    let mut colores_pixeles: Vec<bool> = Vec::new();
    let mut indice = 0;
   

    // Ciclo de render: cada iteración actualiza el estado, redibuja y presenta.
    while window.is_open() && !window.is_key_down(Key::Escape) {
        
         //Estado de células antes de limpiar
        for y in 0..framebuffer_height{
            for x in 0..framebuffer_width{
                colores_pixeles.push(vive_o_muere(&framebuffer, x as i32, y as i32));
            }
        }
        framebuffer.clear();

      
        for y in 0..framebuffer_height{
            for x in 0..framebuffer_width{
                framebuffer.set_current_color(bool_a_color(colores_pixeles[indice]));
                framebuffer.point(x,y);
                indice +=1;
            }
        }
        indice=0; //Reajustamos el indice a 0
        colores_pixeles.clear(); //Limpiamos los puntos
        window
            .update_with_buffer(&framebuffer.buffer, framebuffer_width, framebuffer_height)
            .unwrap();
        
        std::thread::sleep(frame_delay);
    }
}

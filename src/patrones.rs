#![allow(dead_code)]

use crate::framebuffer::Framebuffer;

// Offsets (dx, dy) desde la esquina superior izquierda del patrón.
fn dibujar(fb: &mut Framebuffer, ox: usize, oy: usize, celdas: &[(usize, usize)]) {
    for (dx, dy) in celdas {
        fb.point(ox + dx, oy + dy);
    }
}

/// Nave diagonal. Periodo 4, avanza (1, 1) por ciclo.
pub fn glider(fb: &mut Framebuffer, ox: usize, oy: usize) {
    dibujar(fb, ox, oy, &[(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)]);
}

/// Nave horizontal. Periodo 4, avanza (2, 0) por ciclo.
pub fn lwss(fb: &mut Framebuffer, ox: usize, oy: usize) {
    dibujar(
        fb,
        ox,
        oy,
        &[
            (0, 0), (3, 0),
            (4, 1),
            (0, 2), (4, 2),
            (1, 3), (2, 3), (3, 3), (4, 3),
        ],
    );
}

/// Oscilador periodo 2, 3 células.
pub fn blinker(fb: &mut Framebuffer, ox: usize, oy: usize) {
    dibujar(fb, ox, oy, &[(0, 0), (1, 0), (2, 0)]);
}

/// Oscilador periodo 2, 6 células.
pub fn toad(fb: &mut Framebuffer, ox: usize, oy: usize) {
    dibujar(fb, ox, oy, &[(1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1)]);
}

/// Oscilador periodo 2, 8 células.
pub fn beacon(fb: &mut Framebuffer, ox: usize, oy: usize) {
    dibujar(
        fb,
        ox,
        oy,
        &[(0, 0), (1, 0), (0, 1), (1, 1), (2, 2), (3, 2), (2, 3), (3, 3)],
    );
}

/// Oscilador periodo 3, 48 células en 13x13.
pub fn pulsar(fb: &mut Framebuffer, ox: usize, oy: usize) {
    let mut celdas = Vec::new();
    // Filas 0/5/7/12 llevan tríos horizontales; filas 2-4 y 8-10 llevan los postes.
    for &fila in &[0, 5, 7, 12] {
        for &col in &[2, 3, 4, 8, 9, 10] {
            celdas.push((col, fila));
        }
    }
    for &fila in &[2, 3, 4, 8, 9, 10] {
        for &col in &[0, 5, 7, 12] {
            celdas.push((col, fila));
        }
    }
    dibujar(fb, ox, oy, &celdas);
}

const CANON: [(usize, usize); 36] = [
    (0, 4), (0, 5), (1, 4), (1, 5),
    (10, 4), (10, 5), (10, 6),
    (11, 3), (11, 7),
    (12, 2), (12, 8),
    (13, 2), (13, 8),
    (14, 5),
    (15, 3), (15, 7),
    (16, 4), (16, 5), (16, 6),
    (17, 5),
    (20, 2), (20, 3), (20, 4),
    (21, 2), (21, 3), (21, 4),
    (22, 1), (22, 5),
    (24, 0), (24, 1), (24, 5), (24, 6),
    (34, 2), (34, 3), (35, 2), (35, 3),
];

/// Emite un glider hacia abajo-derecha cada 30 generaciones. 36x9.
pub fn gosper_glider_gun(fb: &mut Framebuffer, ox: usize, oy: usize) {
    gosper_dir(fb, ox, oy, 0);
}

/// Cañón reflejado para que dispare hacia cualquiera de las cuatro diagonales.
/// Reflejar es válido porque la regla de Life no distingue orientación.
/// dir: bit 0 invierte el eje x, bit 1 invierte el eje y.
pub fn gosper_dir(fb: &mut Framebuffer, ox: usize, oy: usize, dir: u8) {
    let celdas: Vec<(usize, usize)> = CANON
        .iter()
        .map(|&(x, y)| {
            let x = if dir & 1 != 0 { 35 - x } else { x };
            let y = if dir & 2 != 0 { 8 - y } else { y };
            (x, y)
        })
        .collect();
    dibujar(fb, ox, oy, &celdas);
}

/// 5 células; se estabiliza hasta la generación 1103.
pub fn r_pentomino(fb: &mut Framebuffer, ox: usize, oy: usize) {
    dibujar(fb, ox, oy, &[(1, 0), (2, 0), (0, 1), (1, 1), (1, 2)]);
}

/// 7 células; se estabiliza hasta la generación 5206.
pub fn acorn(fb: &mut Framebuffer, ox: usize, oy: usize) {
    dibujar(
        fb,
        ox,
        oy,
        &[(1, 0), (3, 1), (0, 2), (1, 2), (4, 2), (5, 2), (6, 2)],
    );
}

// --- Patrones que cubren el tablero completo, sea cual sea su tamaño ---

// xorshift64. La misma semilla siempre produce el mismo tablero, así que un
// resultado interesante se puede volver a ver. Evita depender de la crate rand.
struct Aleatorio(u64);

impl Aleatorio {
    fn nuevo(semilla: u64) -> Self {
        Aleatorio(semilla | 1) // xorshift se queda pegado en cero
    }

    fn porcentaje(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x % 100
    }
}

/// Sopa primordial: llena el tablero al `densidad`% y lo deja evolucionar.
/// Entre 30 y 40 produce el caos más largo antes de estabilizarse.
pub fn sopa(fb: &mut Framebuffer, densidad: u64, semilla: u64) {
    let mut rng = Aleatorio::nuevo(semilla);
    for y in 0..fb.height {
        for x in 0..fb.width {
            if rng.porcentaje() < densidad {
                fb.point(x, y);
            }
        }
    }
}

/// Sopa reflejada en los dos ejes. Como el borde muerto también es simétrico,
/// la simetría se conserva en todas las generaciones: un caleidoscopio.
pub fn sopa_simetrica(fb: &mut Framebuffer, densidad: u64, semilla: u64) {
    let mut rng = Aleatorio::nuevo(semilla);
    let (w, h) = (fb.width, fb.height);
    for y in 0..(h + 1) / 2 {
        for x in 0..(w + 1) / 2 {
            if rng.porcentaje() < densidad {
                fb.point(x, y);
                fb.point(w - 1 - x, y);
                fb.point(x, h - 1 - y);
                fb.point(w - 1 - x, h - 1 - y);
            }
        }
    }
}

/// Glider en cualquiera de las cuatro diagonales. Las reglas de Life son
/// simétricas ante reflexión, así que reflejar el patrón invierte su rumbo.
/// dir: 0 = (+x,+y), 1 = (-x,+y), 2 = (+x,-y), 3 = (-x,-y).
pub fn glider_dir(fb: &mut Framebuffer, ox: usize, oy: usize, dir: u8) {
    let celdas: [(usize, usize); 5] = match dir & 3 {
        0 => [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)],
        1 => [(1, 0), (0, 1), (0, 2), (1, 2), (2, 2)],
        2 => [(0, 0), (1, 0), (2, 0), (2, 1), (1, 2)],
        _ => [(0, 0), (1, 0), (2, 0), (0, 1), (1, 2)],
    };
    dibujar(fb, ox, oy, &celdas);
}

/// Tormenta: gliders en las cuatro diagonales repartidos por todo el tablero.
/// Empiezan a chocar de inmediato y, en un toroide, ni las naves ni los restos
/// pueden salirse: la actividad se sostiene indefinidamente.
pub fn tormenta(fb: &mut Framebuffer, paso: usize, semilla: u64) {
    let mut rng = Aleatorio::nuevo(semilla);
    let mut y = 0;
    while y + 3 <= fb.height {
        let mut x = 0;
        while x + 3 <= fb.width {
            glider_dir(fb, x, y, (rng.porcentaje() % 4) as u8);
            x += paso;
        }
        y += paso;
    }
}

/// Rejilla de gliders en la misma fase: todos avanzan (1, 1) cada 4 generaciones,
/// así que la formación se traslada sin deformarse. Si `paso` divide exacto el
/// ancho y el alto y el tablero está en modo toroide, marcha indefinidamente.
pub fn armada(fb: &mut Framebuffer, paso: usize) {
    let mut y = 0;
    while y + 3 <= fb.height {
        let mut x = 0;
        while x + 3 <= fb.width {
            glider(fb, x, y);
            x += paso;
        }
        y += paso;
    }
}

/// Rejilla de pulsares separados 3 celdas, la distancia mínima a la que no
/// pueden influirse. Todo el tablero late en periodo 3 indefinidamente.
pub fn mosaico_pulsares(fb: &mut Framebuffer) {
    const LADO: usize = 13;
    const PASO: usize = LADO + 3;
    let mut oy = 1;
    while oy + LADO <= fb.height {
        let mut ox = 1;
        while ox + LADO <= fb.width {
            pulsar(fb, ox, oy);
            ox += PASO;
        }
        oy += PASO;
    }
}

// --- Texto permanente ---

const PASO: usize = 4; // bloque de 2 + 2 de separación
const ANCHO_GLIFO: usize = 5;
const ALTO_GLIFO: usize = 7;

// Fuente 5x7. Cada u8 es una fila; el bit 4 es la columna izquierda.
fn glifo(c: char) -> [u8; 7] {
    match c {
        'A' => [0b00100, 0b01010, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'I' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111],
        'N' => [0b10001, 0b11001, 0b10101, 0b10101, 0b10011, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        _ => [0; 7],
    }
}

fn bloque(fb: &mut Framebuffer, x: usize, y: usize) {
    fb.point(x, y);
    fb.point(x + 1, y);
    fb.point(x, y + 1);
    fb.point(x + 1, y + 1);
}

/// Escribe texto con bloques 2x2 sobre una rejilla de paso 4, centrado en el
/// tablero. Con esa separación ninguna célula muerta alcanza 3 vecinos y todo
/// bloque conserva sus 3: el mensaje es un still life y no cambia nunca.
pub fn texto(fb: &mut Framebuffer, lineas: &[&str]) {
    let max_chars = lineas.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    if max_chars == 0 {
        return;
    }
    let cols = max_chars * (ANCHO_GLIFO + 1) - 1;
    let filas = lineas.len() * (ALTO_GLIFO + 2) - 2;
    let ox = fb.width.saturating_sub((cols - 1) * PASO + 2) / 2;
    let oy = fb.height.saturating_sub((filas - 1) * PASO + 2) / 2;

    for (nl, linea) in lineas.iter().enumerate() {
        let sangria = (max_chars - linea.chars().count()) / 2 * (ANCHO_GLIFO + 1);
        for (nc, c) in linea.chars().enumerate() {
            for (fila, bits) in glifo(c).iter().enumerate() {
                for col in 0..ANCHO_GLIFO {
                    if bits & (1 << (ANCHO_GLIFO - 1 - col)) != 0 {
                        bloque(
                            fb,
                            ox + (sangria + nc * (ANCHO_GLIFO + 1) + col) * PASO,
                            oy + (nl * (ALTO_GLIFO + 2) + fila) * PASO,
                        );
                    }
                }
            }
        }
    }
}

/// Requiere un tablero de al menos 186x134.
pub fn rickroll(fb: &mut Framebuffer) {
    texto(fb, &["NEVER", "GONNA", "GIVE YOU", "UP"]);
}

/// Rejilla de cañones de Gosper. Cada uno dispara contra el de abajo y el
/// tablero se satura de colisiones. En un toroide converge a un estado
/// periódico: 720 células cambian por generación indefinidamente.
/// El paso (38, 12) está medido; con (38, 16) todo muere hacia la gen 1000.
pub fn lluvia_de_canones(fb: &mut Framebuffer) {
    let mut oy = 0;
    while oy + 9 <= fb.height {
        let mut ox = 0;
        while ox + 36 <= fb.width {
            gosper_glider_gun(fb, ox, oy);
            ox += 38;
        }
        oy += 12;
    }
}

/// Rejilla de cañones apuntando a las cuatro diagonales. Los flujos se cruzan
/// en todas direcciones y los cañones sobrevivientes reponen las naves que se
/// aniquilan, así que el tablero nunca se queda quieto.
pub fn guerra_de_canones(fb: &mut Framebuffer, semilla: u64) {
    let mut rng = Aleatorio::nuevo(semilla);
    let mut oy = 0;
    while oy + 9 <= fb.height {
        let mut ox = 0;
        while ox + 36 <= fb.width {
            gosper_dir(fb, ox, oy, (rng.porcentaje() % 4) as u8);
            ox += 38;
        }
        oy += 12;
    }
}

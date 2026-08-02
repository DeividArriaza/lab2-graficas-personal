
pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub buffer: Vec<u32>,
    background_color: u32,
    current_color: u32,
    wrap: bool,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Framebuffer {
            width,
            height,
            buffer: vec![0; width * height],
            background_color: 0x000000,
            current_color: 0xFFFFFF,
            wrap: false,
        }
    }

    pub fn clear(&mut self) {
        for pixel in self.buffer.iter_mut() {
            *pixel = self.background_color;
        }
    }

    // usize: indexa el búfer directamente.
    pub fn point(&mut self, x: usize, y: usize) {
        if x < self.width && y < self.height {
            self.buffer[y * self.width + x] = self.current_color;
        }
    }

    pub fn set_background_color(&mut self, color: u32) {
        self.background_color = color;
    }

    pub fn set_current_color(&mut self, color: u32) {
        self.current_color = color;
    }

    // Con wrap el tablero es un toroide: los bordes se conectan entre sí.
    // Sin wrap el exterior es un muro permanente de celdas de fondo.
    pub fn set_wrap(&mut self, wrap: bool) {
        self.wrap = wrap;
    }

    // i32: al consultar vecinos las coordenadas pueden ser negativas.
    pub fn get_point(&self, x: i32, y: i32) -> u32 {
        let (w, h) = (self.width as i32, self.height as i32);
        let (x, y) = if self.wrap {
            (x.rem_euclid(w), y.rem_euclid(h))
        } else if x < 0 || y < 0 || x >= w || y >= h {
            return self.background_color;
        } else {
            (x, y)
        };
        self.buffer[y as usize * self.width + x as usize]
    }

}

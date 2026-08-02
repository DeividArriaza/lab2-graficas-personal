use crate::framebuffer::Framebuffer;


const VIVA: u32 = 0xFFFFFF;
 //Sigo las instrucciones de la regla de la vida
pub fn vive_o_muere(fb: &Framebuffer, x: i32, y: i32) -> bool{
    //Le asigno un valor booleano al color actual (True blanco/False negro)
    let celda_actual_estado = esta_viva(fb.get_point(x,y));
    let mut count = 0;
    let mut init_y = 1;
    let mut init_x = -1;
    for _n in 0..3{
        for _z in 0..3{
            if esta_viva(fb.get_point(x+init_x, y+init_y)) {
                count +=1; 
            }
            init_x+=1;
        }
        init_x=-1;
        init_y-=1;
    }
    if celda_actual_estado { //por el algoritmo que hice, se toma en cuenta el origen, así que se debe eliminar si se contó el origen
        count-=1;
    }

    if celda_actual_estado {
        if count<2 || count>3 { //Underpopulation y Overpopulation
            return false;
        }
        else { //Survival
            return true;
        }

    }
    else{
        if count==3 { //Reproduction
            return true;
        }
        else {
            return false;
        }
    }
    
}

fn esta_viva(color: u32)-> bool{
    color == VIVA
}

pub fn bool_a_color(estado: bool) -> u32{
    if estado{
        return 0xFFFFFF
    }
    else{
        return 0x000000
    }
}

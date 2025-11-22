use wasm_bindgen::prelude::*;
use std::f64::consts::PI;

#[wasm_bindgen]
pub fn update(l: &[f64], w: &[f64], t: f64, x: &mut [f64], y: &mut [f64]) {
    assert_eq!(x.len(), y.len());
    assert_eq!(w.len(), x.len());
    assert_eq!(l.len(), w.len());
    
    let mut c_x: f64 = 0.0;
    let mut c_y: f64 = 0.0;

    for i in 0..w.len() {
        let v_x: f64 = l[i] * (w[i] * t).cos();
        let v_y: f64 = l[i] * (w[i] * t).sin();
        c_x += v_x;
        c_y += v_y;
        x[i] = c_x;
        y[i] = c_y;
    }
}

#[wasm_bindgen]
pub fn update_rgb(color: &mut [i32],w:f64, t:f64) {
    assert_eq!(color.len(),3); // only 3 channel
    
    color[0] = (127.5+127.5*((w*t).cos())).floor() as i32;
    color[1] = (127.5+127.5*((w*t - (2.0*PI)/3.0).cos())).floor() as i32;
    color[2] = (127.5+127.5*((w*t - (4.0*PI)/3.0).cos())).floor() as i32;
}
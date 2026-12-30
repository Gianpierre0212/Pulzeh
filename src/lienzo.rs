//! Rasterizador para las mallas de egui. Una superficie BGRA, sin contexto 3D ni
//! copias permanentes de la ventana. Texturas y vértices usan alfa premultiplicada.
use egui::{
    ColorImage, TextureId, TexturesDelta,
    epaint::{ClippedPrimitive, Primitive, Vertex},
};
use std::{collections::HashMap, sync::Arc};
use windows_sys::Win32::{Foundation::HWND, Graphics::Gdi::*};

#[derive(Default)]
pub struct Lienzo {
    texturas: HashMap<TextureId, Arc<ColorImage>>,
    pixeles: Vec<u32>,
    ancho: usize,
    alto: usize,
}
fn empaquetar([r, g, b, a]: [u8; 4]) -> u32 {
    u32::from_le_bytes([b, g, r, a])
}
fn mezclar(fondo: u32, tinta: [u8; 4]) -> u32 {
    if tinta[3] == 255 {
        return empaquetar(tinta);
    }
    let [b, g, r, _] = fondo.to_le_bytes();
    let inv = 255 - u16::from(tinta[3]);
    let canal = |x: u8, y: u8| x.saturating_add(((u16::from(y) * inv + 127) / 255) as u8);
    empaquetar([
        canal(tinta[0], r),
        canal(tinta[1], g),
        canal(tinta[2], b),
        255,
    ])
}

#[derive(Clone, Copy)]
struct Punto {
    x: f32,
    y: f32,
    atrib: [f32; 6],
}
impl Punto {
    fn nuevo(v: Vertex, escala: f32, textura: &ColorImage) -> Self {
        let [r, g, b, a] = v.color.to_array().map(f32::from);
        Self {
            x: v.pos.x * escala,
            y: v.pos.y * escala,
            atrib: [
                r,
                g,
                b,
                a,
                v.uv.x * textura.width() as f32,
                v.uv.y * textura.height() as f32,
            ],
        }
    }
    fn borde(self, fin: Self, y: f32) -> Self {
        let t = (y - self.y) / (fin.y - self.y);
        Self {
            x: self.x + (fin.x - self.x) * t,
            y,
            atrib: std::array::from_fn(|j| self.atrib[j] + (fin.atrib[j] - self.atrib[j]) * t),
        }
    }
}

fn muestra(textura: &ColorImage, u: f32, v: f32) -> [u8; 4] {
    let x = (u as usize).min(textura.width() - 1);
    let y = (v as usize).min(textura.height() - 1);
    textura.pixels[y * textura.width() + x].to_array()
}

fn tramo(fila: &mut [u32], izq: Punto, der: Punto, textura: &ColorImage, limite: [usize; 4]) {
    let ini = (((izq.x - 0.5).ceil() as usize).max(limite[0])).min(limite[2]);
    let fin = ((der.x - 0.5).ceil() as usize).min(limite[2]);
    if fin <= ini {
        return;
    }
    let salida = &mut fila[ini..fin];
    let plano = izq.atrib == der.atrib && izq.atrib[4] == 0. && izq.atrib[5] == 0.;
    if plano {
        let c = std::array::from_fn(|j| izq.atrib[j] as u8);
        if c[3] == 255 {
            salida.fill(empaquetar(c))
        } else {
            for v in salida {
                *v = mezclar(*v, c);
            }
        }
        return;
    }
    let paso: [f32; 6] = std::array::from_fn(|j| (der.atrib[j] - izq.atrib[j]) / (der.x - izq.x));
    let mut t: [f32; 6] =
        std::array::from_fn(|j| izq.atrib[j] + paso[j] * (ini as f32 + 0.5 - izq.x));
    // Los fondos opacos no necesitan muestrear el atlas ni mezclar con el destino.
    if t[3] == 255. && paso[3] == 0. && t[4] == 0. && t[5] == 0. && paso[4] == 0. && paso[5] == 0. {
        for v in salida {
            *v = empaquetar([
                (t[0] + 0.5) as u8,
                (t[1] + 0.5) as u8,
                (t[2] + 0.5) as u8,
                255,
            ]);
            for j in 0..3 {
                t[j] += paso[j];
            }
        }
        return;
    }
    // Los glifos de una misma fila comparten la tinta. Al recorrer el atlas
    // solo varían las coordenadas de textura, no los cuatro canales del texto.
    if paso[..4] == [0.; 4] && (t[4] != 0. || t[5] != 0.) && paso[5] == 0. {
        let tinta: [u8; 4] = std::array::from_fn(|j| t[j].round() as u8);
        for v in salida {
            let tex = muestra(textura, t[4], t[5]);
            if tex != [0; 4] {
                let c = if tex == [255; 4] {
                    tinta
                } else {
                    std::array::from_fn(|j| {
                        ((u16::from(tinta[j]) * u16::from(tex[j]) + 127) / 255) as u8
                    })
                };
                *v = mezclar(*v, c);
            }
            t[4] += paso[4];
        }
        return;
    }
    for v in salida {
        let mut c: [u8; 4] = std::array::from_fn(|j| t[j].round() as u8);
        if t[4] != 0. || t[5] != 0. {
            let tex = muestra(textura, t[4], t[5]);
            for j in 0..4 {
                c[j] = ((u16::from(c[j]) * u16::from(tex[j]) + 127) / 255) as u8;
            }
        }
        *v = mezclar(*v, c);
        for j in 0..6 {
            t[j] += paso[j];
        }
    }
}

impl Lienzo {
    pub fn actualizar(&mut self, delta: &TexturesDelta) {
        for (id, cambio) in &delta.set {
            let egui::ImageData::Color(im) = &cambio.image;
            if let Some([x, y]) = cambio.pos {
                if let Some(base) = self.texturas.get_mut(id) {
                    let base = Arc::make_mut(base);
                    let ancho = base.width();
                    if x + im.width() <= ancho && y + im.height() <= base.height() {
                        for (fila, datos) in im.pixels.chunks(im.width()).enumerate() {
                            let desde = (fila + y) * ancho + x;
                            base.pixels[desde..desde + datos.len()].copy_from_slice(datos);
                        }
                    }
                }
            } else {
                self.texturas.insert(*id, im.clone());
            }
        }
    }
    pub fn liberar(&mut self, delta: TexturesDelta) {
        for id in delta.free {
            self.texturas.remove(&id);
        }
    }
    pub fn suspender(&mut self) {
        self.pixeles = Vec::new();
    }
    pub fn dibujar(
        &mut self,
        ancho: usize,
        alto: usize,
        escala: f32,
        formas: Vec<ClippedPrimitive>,
    ) {
        self.ancho = ancho;
        self.alto = alto;
        self.pixeles.resize(ancho * alto, 0);
        for forma in formas {
            let Primitive::Mesh(m) = forma.primitive else {
                continue;
            };
            let Some(tex) = self.texturas.get(&m.texture_id) else {
                continue;
            };
            let r = forma.clip_rect;
            let lim = [
                (r.min.x * escala).round() as usize,
                (r.min.y * escala).round() as usize,
                ((r.max.x * escala).round() as usize).min(ancho),
                ((r.max.y * escala).round() as usize).min(alto),
            ];
            for indices in m.indices.as_chunks::<3>().0 {
                let mut v = indices.map(|j| Punto::nuevo(m.vertices[j as usize], escala, tex));
                v.sort_unstable_by(|a, b| a.y.total_cmp(&b.y));
                let [a, b, c] = v;
                let y0 = (((a.y - 0.5).ceil() as usize).max(lim[1])).min(alto);
                let y1 = ((c.y - 0.5).ceil() as usize).min(lim[3]);
                for y in y0..y1 {
                    let centro = y as f32 + 0.5;
                    let mut izq = a.borde(c, centro);
                    let mut der = if centro < b.y {
                        a.borde(b, centro)
                    } else {
                        b.borde(c, centro)
                    };
                    if izq.x > der.x {
                        std::mem::swap(&mut izq, &mut der);
                    }
                    tramo(
                        &mut self.pixeles[y * ancho..(y + 1) * ancho],
                        izq,
                        der,
                        tex,
                        lim,
                    );
                }
            }
        }
    }

    #[cfg(debug_assertions)]
    pub fn captura(&self) -> Arc<ColorImage> {
        Arc::new(ColorImage::new(
            [self.ancho, self.alto],
            self.pixeles
                .iter()
                .map(|p| {
                    let [b, g, r, _] = p.to_le_bytes();
                    egui::Color32::from_rgb(r, g, b)
                })
                .collect(),
        ))
    }

    pub fn presentar(&self, ventana: HWND) -> bool {
        let (w, h) = (self.ancho as i32, self.alto as i32);
        if w == 0 || h == 0 || self.pixeles.len() != self.ancho * self.alto {
            return false;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        // SAFETY: HWND procede de la ventana viva del hilo actual. Un u32 por píxel,
        // filas alineadas a 4 bytes. GDI termina de leer el vector antes de ReleaseDC.
        unsafe {
            let dc = GetDC(ventana);
            if dc.is_null() {
                return false;
            }
            let n = StretchDIBits(
                dc,
                0,
                0,
                w,
                h,
                0,
                0,
                w,
                h,
                self.pixeles.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            ReleaseDC(ventana, dc);
            n != 0 && n != -1
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn una_fila_de_texto_respeta_cobertura_y_recorte() {
        let blanco = egui::Color32::WHITE;
        let medio = egui::Color32::from_rgba_premultiplied(128, 128, 128, 128);
        let tex = ColorImage::new(
            [4, 1],
            vec![blanco, egui::Color32::TRANSPARENT, medio, blanco],
        );
        let izq = Punto {
            x: 0.,
            y: 0.,
            atrib: [255., 0., 0., 255., 0., 0.5],
        };
        let der = Punto {
            x: 4.,
            y: 0.,
            atrib: [255., 0., 0., 255., 4., 0.5],
        };
        let mut fila = [0xff0000ff; 4];
        tramo(&mut fila, izq, der, &tex, [1, 0, 4, 1]);
        assert_eq!(fila, [0xff0000ff, 0xff0000ff, 0xff80007f, 0xffff0000]);
    }
    #[test]
    fn mezcla_premultiplicada_sin_cambiar_canales() {
        assert_eq!(mezclar(0xff0000ff, [128, 0, 0, 128]), 0xff80007f);
        assert_eq!(mezclar(0xff113355, [0; 4]), 0xff113355);
    }
}

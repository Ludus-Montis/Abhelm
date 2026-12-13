//! Rasterising a glyph screen: each cell drawn with the 8×8 bitmap font at twice its size
//! (reverse video with its colours swapped), as a binary PPM picture that `ffmpeg` encodes into the showcase clip and stills.

use font8x8::UnicodeFonts;
use ratatui::buffer::{Buffer, Cell};
use ratatui::style::{Color, Modifier};

/// How many pixels a font pixel becomes, each way.
const SCALE: usize = 2;
/// A glyph's size in font pixels.
const GLYPH: usize = 8;
const CELL_PIXELS: usize = GLYPH * SCALE;
/// The colours a cell uses when it names none.
const DEFAULT_FOREGROUND: [u8; 3] = [0xd8, 0xd8, 0xd0];
const DEFAULT_BACKGROUND: [u8; 3] = [0x10, 0x12, 0x16];

/// `buffer` as a binary PPM (`P6`): 16×16 pixels a cell.
pub fn ppm(buffer: &Buffer) -> Vec<u8> {
    let columns = usize::from(buffer.area.width);
    let rows = usize::from(buffer.area.height);
    let (width, height) = (columns * CELL_PIXELS, rows * CELL_PIXELS);
    let mut pixels = vec![0_u8; width * height * 3];
    for (index, cell) in buffer.content().iter().enumerate() {
        let (column, row) = (index % columns.max(1), index / columns.max(1));
        paint_cell(
            &mut pixels,
            width,
            column * CELL_PIXELS,
            row * CELL_PIXELS,
            cell,
        );
    }
    let mut picture = format!("P6\n{width} {height}\n255\n").into_bytes();
    picture.extend_from_slice(&pixels);
    picture
}

/// Paints `cell` with its top-left corner at pixel (`left`, `top`).
fn paint_cell(pixels: &mut [u8], width: usize, left: usize, top: usize, cell: &Cell) {
    let mut foreground = rgb(cell.fg).unwrap_or(DEFAULT_FOREGROUND);
    let mut background = rgb(cell.bg).unwrap_or(DEFAULT_BACKGROUND);
    if cell.modifier.contains(Modifier::REVERSED) {
        std::mem::swap(&mut foreground, &mut background);
    }
    let glyph = glyph_rows(cell.symbol());
    for y in 0..CELL_PIXELS {
        let bits = glyph.get(y / SCALE).copied().unwrap_or(0);
        for x in 0..CELL_PIXELS {
            let lit = bits & (1 << (x / SCALE)) != 0;
            let colour = if lit { foreground } else { background };
            let at = ((top + y) * width + left + x) * 3;
            if let Some(pixel) = pixels.get_mut(at..at + 3) {
                pixel.copy_from_slice(&colour);
            }
        }
    }
}

/// The font's eight rows for the symbol's first character; blank when the font lacks it.
fn glyph_rows(symbol: &str) -> [u8; GLYPH] {
    symbol
        .chars()
        .next()
        .and_then(|character| {
            font8x8::BASIC_FONTS
                .get(character)
                .or_else(|| font8x8::BOX_FONTS.get(character))
                .or_else(|| font8x8::LATIN_FONTS.get(character))
                .or_else(|| font8x8::MISC_FONTS.get(character))
        })
        .unwrap_or([0; GLYPH])
}

/// A cell colour in RGB; `None` for the terminal's default.
fn rgb(colour: Color) -> Option<[u8; 3]> {
    Some(match colour {
        Color::Reset => return None,
        Color::Black => [0x10, 0x12, 0x16],
        Color::Red => [0xd0, 0x50, 0x50],
        Color::Green => [0x60, 0xb0, 0x60],
        Color::Yellow => [0xd0, 0xb0, 0x50],
        Color::Blue => [0x50, 0x70, 0xd0],
        Color::Magenta => [0xb0, 0x60, 0xb0],
        Color::Cyan => [0x50, 0xb0, 0xc0],
        Color::Gray => [0xb0, 0xb0, 0xb0],
        Color::DarkGray => [0x70, 0x70, 0x70],
        Color::Rgb(red, green, blue) => [red, green, blue],
        _ => DEFAULT_FOREGROUND,
    })
}

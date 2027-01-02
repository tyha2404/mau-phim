//! Hình trên nút: vẽ trên lưới 24, cùng một độ dày nét.

use std::f32::consts::TAU;

use gpui_kit::{Bounds, IntoElement, PathBuilder, Pixels, canvas, point, prelude::*, px};

use crate::theme::colour;

type At = (f32, f32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Colour,
    Detail,
    Areas,
    Spots,
    Crop,
    Pair,
    Minus,
    Plus,
    Eye,
    Undo,
    Redo,
    Folder,
    Up,
    Down,
    Trash,
    /// Khung lấy nét.
    Focus,
}

/// Cung tròn từ phần `from` tới `to` của một vòng, bắt đầu ở bên phải và đi xuống.
fn arc((x, y): At, radius: f32, from: f32, to: f32) -> Vec<At> {
    const STEPS: usize = 28;
    let at = |i: usize| (from + (to - from) * i as f32 / STEPS as f32) * TAU;
    (0..=STEPS).map(|i| (x + radius * at(i).cos(), y + radius * at(i).sin())).collect()
}

fn frame(x: f32, y: f32, width: f32, height: f32) -> Vec<At> {
    vec![(x, y), (x + width, y), (x + width, y + height), (x, y + height), (x, y), (x + 1., y)]
}

fn mirrored(lines: Vec<Vec<At>>) -> Vec<Vec<At>> {
    lines.into_iter().map(|line| line.into_iter().map(|(x, y)| (24. - x, y)).collect()).collect()
}

fn lines(icon: Icon) -> Vec<Vec<At>> {
    let ring = |centre, radius| arc(centre, radius, 0., 1.02);
    match icon {
        Icon::Colour => vec![
            ring((12., 12.), 9.),
            vec![(12., 3.), (12., 21.)],
            vec![(12., 8.), (19.8, 8.)],
            vec![(12., 12.5), (21., 12.5)],
            vec![(12., 17.), (19.4, 17.)],
        ],
        Icon::Detail => vec![
            vec![(3., 7.), (12.5, 7.)],
            ring((15., 7.), 2.5),
            vec![(17.5, 7.), (21., 7.)],
            vec![(3., 17.), (6.5, 17.)],
            ring((9., 17.), 2.5),
            vec![(11.5, 17.), (21., 17.)],
        ],
        Icon::Areas => {
            let dashes = (0..8).map(|i| arc((12., 12.), 9., i as f32 / 8., i as f32 / 8. + 0.075));
            dashes.chain([ring((12., 12.), 2.5)]).collect()
        }
        // Miếng băng dán, nghiêng.
        Icon::Spots => vec![
            vec![(3.6, 14.6), (14.6, 3.6)],
            arc((17.1, 6.9), 4.1, -0.625 + 0.98, -0.125 + 1.27),
            vec![(20.4, 9.4), (9.4, 20.4)],
            arc((6.9, 17.1), 4.1, 0.1, 0.65),
            vec![(8.2, 10.), (14., 15.8)],
            vec![(10., 8.2), (15.8, 14.)],
        ],
        Icon::Crop => vec![vec![(7., 2.), (7., 17.), (22., 17.)], vec![(2., 7.), (17., 7.), (17., 22.)]],
        Icon::Pair => vec![frame(3., 5., 7.5, 14.), frame(13.5, 5., 7.5, 14.)],
        Icon::Minus => vec![vec![(5., 12.), (19., 12.)]],
        Icon::Plus => vec![vec![(5., 12.), (19., 12.)], vec![(12., 5.), (12., 19.)]],
        Icon::Eye => {
            vec![arc((12., 18.5), 12., 0.592, 0.908), arc((12., 5.5), 12., 0.092, 0.408), ring((12., 12.), 2.8)]
        }
        Icon::Undo => {
            let mut hook = vec![(4., 9.), (14.5, 9.)];
            hook.extend(arc((14.5, 14.5), 5.5, -0.25, 0.25));
            hook.push((11., 20.));
            vec![vec![(9., 4.), (4., 9.), (9., 14.)], hook]
        }
        Icon::Redo => mirrored(lines(Icon::Undo)),
        Icon::Folder => {
            vec![vec![(3., 6.), (3., 19.), (21., 19.), (21., 8.), (12., 8.), (10., 5.), (3., 5.), (3., 7.)]]
        }
        Icon::Up => vec![vec![(6., 15.), (12., 9.), (18., 15.)]],
        Icon::Down => vec![vec![(6., 9.), (12., 15.), (18., 9.)]],
        Icon::Trash => vec![
            vec![(4., 7.), (20., 7.)],
            vec![(9., 7.), (9., 4.), (15., 4.), (15., 7.)],
            vec![(6., 7.), (7., 20.), (17., 20.), (18., 7.)],
            vec![(10., 11.), (10., 16.)],
            vec![(14., 11.), (14., 16.)],
        ],
        Icon::Focus => vec![
            vec![(3., 8.), (3., 3.), (8., 3.)],
            vec![(16., 3.), (21., 3.), (21., 8.)],
            vec![(21., 16.), (21., 21.), (16., 21.)],
            vec![(8., 21.), (3., 21.), (3., 16.)],
            ring((12., 12.), 3.),
        ],
    }
}

pub fn icon(icon: Icon, side: f32, hue: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window, _| {
            let scale = side / 24.;
            for line in lines(icon) {
                let mut path = PathBuilder::stroke(px(1.8 * scale.max(0.75)));
                for (i, (x, y)) in line.into_iter().enumerate() {
                    let at = bounds.origin + point(px(x * scale), px(y * scale));
                    if i == 0 { path.move_to(at) } else { path.line_to(at) }
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, colour(hue));
                }
            }
        },
    )
    .size(px(side))
    .flex_shrink_0()
}

use super::{ImageRefMut, box_blur_horz, box_blur_vert};
use rgb::RGBA8;
use rstest::rstest;

const CHANNELS: usize = 4;
type Pixel = [u8; CHANNELS];

const ONE: &[Pixel] = &[[210, 120, 60, 240]];
const ONE_RADIUS_1: &[Pixel] = &[[70, 40, 20, 80]];
const ONE_RADIUS_2: &[Pixel] = &[[42, 24, 12, 48]];
const LINE: &[Pixel] = &[[90, 45, 0, 180], [180, 90, 30, 210], [0, 45, 90, 120]];
const LINE_RADIUS_1: &[Pixel] = &[[90, 45, 10, 130], [90, 60, 40, 170], [60, 45, 40, 110]];
const SINGLE_RADIUS_1: &[Pixel] = &[[30, 15, 0, 60], [60, 30, 10, 70], [0, 15, 30, 40]];
const LINE_RADIUS_2: &[Pixel] = &[[54, 36, 24, 102]; 3];
const SINGLE_RADIUS_2: &[Pixel] = &[[18, 9, 0, 36], [36, 18, 6, 42], [0, 9, 18, 24]];
const GRID: &[Pixel] = &[
    [90, 45, 0, 180],
    [180, 90, 30, 210],
    [0, 45, 90, 120],
    [30, 60, 120, 150],
    [60, 120, 30, 180],
    [120, 0, 60, 150],
];
const GRID_HORZ: &[Pixel] = &[
    [90, 45, 10, 130],
    [90, 60, 40, 170],
    [60, 45, 40, 110],
    [30, 60, 50, 110],
    [70, 60, 70, 160],
    [60, 40, 30, 110],
];
const GRID_VERT: &[Pixel] = &[
    [40, 35, 40, 110],
    [80, 70, 20, 130],
    [40, 15, 50, 90],
    [40, 35, 40, 110],
    [80, 70, 20, 130],
    [40, 15, 50, 90],
];

fn pixels(values: &[Pixel]) -> Vec<RGBA8> {
    values
        .iter()
        .map(|&[r, g, b, a]| {
            assert!(r <= a && g <= a && b <= a);
            RGBA8 { r, g, b, a }
        })
        .collect()
}

fn run_axis(width: u32, height: u32, radius: usize, input: &[Pixel], vertical: bool) -> Vec<RGBA8> {
    let mut source = pixels(input);
    let mut output = vec![RGBA8::default(); source.len()];
    let source = ImageRefMut::new(width, height, &mut source);
    let mut output_view = ImageRefMut::new(width, height, &mut output);
    if vertical {
        box_blur_vert(radius, &source, &mut output_view);
    } else {
        box_blur_horz(radius, &source, &mut output_view);
    }
    output
}

#[rstest]
#[case(1, 1, 0, ONE, ONE, ONE)]
#[case(1, 1, 1, ONE, ONE_RADIUS_1, ONE_RADIUS_1)]
#[case(1, 1, 2, ONE, ONE_RADIUS_2, ONE_RADIUS_2)]
#[case(3, 1, 1, LINE, LINE_RADIUS_1, SINGLE_RADIUS_1)]
#[case(1, 3, 1, LINE, SINGLE_RADIUS_1, LINE_RADIUS_1)]
#[case(3, 1, 2, LINE, LINE_RADIUS_2, SINGLE_RADIUS_2)]
#[case(1, 3, 2, LINE, SINGLE_RADIUS_2, LINE_RADIUS_2)]
#[case(3, 2, 0, GRID, GRID, GRID)]
#[case(3, 2, 1, GRID, GRID_HORZ, GRID_VERT)]
fn zero_extended_blur_by_axis(
    #[case] width: u32,
    #[case] height: u32,
    #[case] radius: usize,
    #[case] input: &[Pixel],
    #[case] horizontal: &[Pixel],
    #[case] vertical: &[Pixel],
) {
    assert_eq!(
        run_axis(width, height, radius, input, false),
        pixels(horizontal)
    );
    assert_eq!(
        run_axis(width, height, radius, input, true),
        pixels(vertical)
    );
}

fn direct_average(input: &[Pixel], width: usize, i: usize, radius: usize, vertical: bool) -> RGBA8 {
    let step = if vertical { width } else { 1 };
    let position = if vertical { i / width } else { i % width };
    let length = if vertical { input.len() / width } else { width };
    let start = i - position.min(radius) * step;
    let end = i + (length - position - 1).min(radius) * step;
    let channels: Pixel = std::array::from_fn(|channel| {
        let sum: usize = (start..=end)
            .step_by(step)
            .map(|j| usize::from(input[j][channel]))
            .sum();
        ((sum + radius) / (2 * radius + 1)) as u8
    });
    let [r, g, b, a] = channels;
    RGBA8 { r, g, b, a }
}

#[test]
fn repeated_pixels_keep_the_rolling_sum_across_color_and_alpha_changes() {
    let width = 19;
    let height = 13;
    let mut input = vec![[12, 35, 53, 128]; width * height];
    input[width + 1] = [0; CHANNELS];
    input[width * 5 + 7] = [12, 35, 53, 192];
    input[width * 5 + 10] = [12, 35, 53, 192];
    input[width * 9 + 7] = [10, 15, 20, 128];
    for vertical in [false, true] {
        for radius in [1, 2, 5, 10, 21] {
            let actual = run_axis(width as u32, height as u32, radius, &input, vertical);
            for (i, pixel) in actual.into_iter().enumerate() {
                let expected = direct_average(&input, width, i, radius, vertical);
                assert_eq!(
                    pixel, expected,
                    "vertical={vertical}, radius={radius}, i={i}"
                );
            }
        }
    }
}

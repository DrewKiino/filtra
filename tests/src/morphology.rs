//! Filter primitive feMorphology (§9.17).

use crate::check;

#[test]
fn below_half() {
    check("morphology/below_half");
}

#[test]
fn dilate() {
    check("morphology/dilate");
}

#[test]
fn erode() {
    check("morphology/erode");
}

#[test]
fn fractional() {
    check("morphology/fractional");
}

#[test]
fn huge_dilate() {
    check("morphology/huge_dilate");
}

#[test]
fn huge_erode() {
    check("morphology/huge_erode");
}

#[test]
fn negative_radius() {
    check("morphology/negative_radius");
}

#[test]
fn no_radius() {
    check("morphology/no_radius");
}

#[test]
fn one_radius_zero() {
    check("morphology/one_radius_zero");
}

#[test]
fn radius_xy() {
    check("morphology/radius_xy");
}

#[test]
fn radius_xy_flipped() {
    check("morphology/radius_xy_flipped");
}

#[test]
fn region_edge() {
    check("morphology/region_edge");
}

#[test]
fn source_alpha() {
    check("morphology/source_alpha");
}

#[test]
fn subregion() {
    check("morphology/subregion");
}

#[test]
fn too_many_values() {
    check("morphology/too_many_values");
}

#[test]
fn zero_radius() {
    check("morphology/zero_radius");
}

fn dilated_row(radius: &str) -> Vec<u8> {
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="9" height="1" viewBox="0 0 9 1">
  <filter id="f" filterUnits="userSpaceOnUse" x="0" y="0" width="9" height="1">
    <feMorphology operator="dilate" radius="{radius}"/>
  </filter>
  <g filter="url(#f)">
    <rect x="4" y="0" width="1" height="1" fill="#000000"/>
  </g>
</svg>"##
    );
    let pixmap = crate::render(&crate::svg::parse(&svg));
    pixmap
        .data_as_u8_slice()
        .chunks(4)
        .map(|pixel| pixel[3])
        .collect()
}

#[test]
fn the_window_reaches_the_radius_on_both_sides() {
    assert_eq!(dilated_row("2 0.5"), [0, 0, 255, 255, 255, 255, 255, 0, 0]);
}

#[test]
fn a_fractional_radius_floors() {
    assert_eq!(dilated_row("1.9 0.5"), [0, 0, 0, 255, 255, 255, 0, 0, 0]);
}

#[test]
fn a_radius_under_one_leaves_the_image_alone() {
    assert_eq!(dilated_row("0.5 0.5"), [0, 0, 0, 0, 255, 0, 0, 0, 0]);
}

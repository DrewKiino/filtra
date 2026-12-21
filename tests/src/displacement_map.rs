//! Filter primitive feDisplacementMap (§9.11).

use crate::check;

#[test]
fn channels() {
    check("displacement_map/channels");
}

#[test]
fn default_channels() {
    check("displacement_map/default_channels");
}

#[test]
fn half_pixel() {
    check("displacement_map/half_pixel");
}

#[test]
fn half_pixel_flipped() {
    check("displacement_map/half_pixel_flipped");
}

#[test]
fn huge_scale() {
    check("displacement_map/huge_scale");
}

#[test]
fn linear_rgb_map() {
    check("displacement_map/linear_rgb_map");
}

#[test]
fn negative_scale() {
    check("displacement_map/negative_scale");
}

#[test]
fn outside_input() {
    check("displacement_map/outside_input");
}

#[test]
fn outside_map() {
    check("displacement_map/outside_map");
}

#[test]
fn srgb_map() {
    check("displacement_map/srgb_map");
}

#[test]
fn translucent_map() {
    check("displacement_map/translucent_map");
}

#[test]
fn turbulence() {
    check("displacement_map/turbulence");
}

#[test]
fn zero_scale() {
    check("displacement_map/zero_scale");
}

fn displaced_alpha(flood: &str, opacity: &str, scale: &str) -> Vec<u8> {
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8" viewBox="0 0 8 8">
  <filter id="f" filterUnits="userSpaceOnUse" x="0" y="0" width="8" height="8" color-interpolation-filters="sRGB">
    <feFlood flood-color="{flood}" flood-opacity="{opacity}" result="map"/>
    <feDisplacementMap in="SourceGraphic" in2="map" scale="{scale}" xChannelSelector="R" yChannelSelector="G"/>
  </filter>
  <g filter="url(#f)">
    <rect x="3" y="3" width="1" height="1" fill="#000000"/>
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

fn opaque_pixels(alphas: &[u8]) -> Vec<(usize, usize)> {
    (alphas.iter().enumerate())
        .filter(|&(_, &alpha)| alpha == 255)
        .map(|(i, _)| (i % 8, i / 8))
        .collect()
}

#[test]
fn a_half_transparent_map_displaces_by_its_straight_colour() {
    assert_eq!(
        opaque_pixels(&displaced_alpha("#ffffff", "0.5", "6")),
        [(0, 0)]
    );
}

#[test]
fn the_full_channel_moves_half_the_scale_truncated() {
    assert_eq!(
        opaque_pixels(&displaced_alpha("#ffffff", "1", "6")),
        [(0, 0)]
    );
    assert_eq!(
        opaque_pixels(&displaced_alpha("#ffffff", "1", "2")),
        [(2, 2)]
    );
}

#[test]
fn the_empty_channel_truncates_toward_zero() {
    assert_eq!(
        opaque_pixels(&displaced_alpha("#000000", "1", "6")),
        [(5, 5)]
    );
    assert_eq!(
        opaque_pixels(&displaced_alpha("#000000", "1", "2")),
        [(3, 3)]
    );
}

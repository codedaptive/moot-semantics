use candle_core::Device;

use crate::attention_masks::local_mask;

#[test]
fn local_attention_matches_modernbert_window_radius() {
    let mask = local_mask(131, 128 / 2, &Device::Cpu)
        .unwrap()
        .flatten_all()
        .unwrap()
        .to_vec1::<f32>()
        .unwrap();
    assert_eq!(mask[64], 0.0);
    assert!(mask[65].is_infinite());
    assert_eq!(mask[65 * 131 + 1], 0.0);
    assert!(mask[65 * 131].is_infinite());
}

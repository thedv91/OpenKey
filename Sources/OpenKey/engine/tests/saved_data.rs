//! Saved data that ends early, as a damaged preference would, loads what is whole and stops.
//! Saved data merged into the macros there are adds to them.

use openkey_engine::macros::Macros;
use openkey_engine::smart_switch::SmartSwitch;

#[test]
fn macro_data_cut_anywhere_keeps_the_macros_before_the_cut() {
    let mut saved = Macros::new();
    saved.add(b"ko", "không".as_bytes(), 0);
    saved.add(b"btw", b"by the way", 0);
    saved.add("đc".as_bytes(), "địa chỉ".as_bytes(), 0);
    let data = saved.save_data();
    let all: Vec<(Vec<u8>, Vec<u8>)> = saved
        .all()
        .map(|(text, content)| (text.to_vec(), content.to_vec()))
        .collect();

    for cut in 0..=data.len() {
        let mut loaded = Macros::new();
        loaded.load(&data[..cut], 0);
        let kept: Vec<(Vec<u8>, Vec<u8>)> = loaded
            .all()
            .map(|(text, content)| (text.to_vec(), content.to_vec()))
            .collect();
        assert!(all.starts_with(&kept), "cut at {cut}");
        assert_eq!(kept.len() == all.len(), cut == data.len(), "cut at {cut}");
    }
}

#[test]
fn merging_saved_macros_keeps_the_content_of_the_ones_there_are() {
    let mut saved = Macros::new();
    saved.add(b"ko", b"saved", 0);
    saved.add(b"btw", b"by the way", 0);

    let mut macros = Macros::new();
    macros.add(b"ko", "không".as_bytes(), 0);
    macros.add(b"dc", "địa chỉ".as_bytes(), 0);
    macros.merge(&saved.save_data(), 0);

    let mut expected = Macros::new();
    expected.add(b"ko", "không".as_bytes(), 0);
    expected.add(b"btw", b"by the way", 0);
    expected.add(b"dc", "địa chỉ".as_bytes(), 0);
    assert_eq!(macros.save_data(), expected.save_data());
}

#[test]
fn smart_switch_data_cut_anywhere_keeps_the_apps_before_the_cut() {
    let mut saved = SmartSwitch::new();
    saved.set_app_input_method_status(b"com.apple.Terminal", 0);
    saved.set_app_input_method_status(b"com.apple.TextEdit", 1);
    saved.set_app_input_method_status(b"org.mozilla.firefox", 3);
    let data = saved.save_data();

    for cut in 0..=data.len() {
        let mut loaded = SmartSwitch::new();
        loaded.load(&data[..cut]);
        let kept = loaded.save_data();
        // After the two bytes of the count, the apps kept are the first ones of the saved data.
        assert!(data[2..].starts_with(&kept[2..]), "cut at {cut}");
        assert_eq!(kept == data, cut == data.len(), "cut at {cut}");
    }
}

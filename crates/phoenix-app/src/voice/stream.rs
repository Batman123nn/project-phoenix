pub use phoenix_voice_session::stream::*;

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn preview_is_a_small_jpeg() {
        let rgba = vec![200u8; 64 * 36 * 4];
        let url = preview_jpeg(64, 36, &rgba).unwrap();
        assert!(url.starts_with("data:image/jpeg;base64,"));
        assert!(is_black(&[0, 0, 0, 255, 0, 0, 0, 255]));
        assert!(!is_black(&rgba));
    }
}

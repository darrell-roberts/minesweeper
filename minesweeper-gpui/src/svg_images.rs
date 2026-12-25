//! Static multi color svg images.
use gpui::{Image, ImageFormat};
use std::sync::{Arc, LazyLock};

/// Flag svg
pub static FLAG: LazyLock<Arc<Image>> =
    LazyLock::new(|| image(include_bytes!("../../svg/flag.svg")));

/// Clock svg
pub static CLOCK: LazyLock<Arc<Image>> =
    LazyLock::new(|| image(include_bytes!("../../svg/clock.svg")));

/// Bomb svg
pub static BOMB: LazyLock<Arc<Image>> =
    LazyLock::new(|| image(include_bytes!("../../svg/bomb.svg")));

/// Trophy svg
pub static TROPHY: LazyLock<Arc<Image>> =
    LazyLock::new(|| image(include_bytes!("../../svg/trophy-color.svg")));

fn image(bytes: &[u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec()))
}

/// Animated gif of an explding mine.
pub static EXPLODING_MINE: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Gif,
        include_bytes!("../../svg/exploding-mine.gif").to_vec(),
    ))
});
